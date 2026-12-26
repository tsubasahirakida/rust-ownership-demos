use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use anyhow::Context;
use clap::{Parser, Subcommand};

/// テキストの単語の出現回数を数える
#[derive(Parser)]
#[command(name = "wordfreq", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 出現回数の多い順に表示する
    Top {
        /// 入力ファイル。省略すると標準入力を読む
        file: Option<PathBuf>,

        /// 表示する件数
        #[arg(short = 'n', long, default_value_t = 10)]
        top: usize,

        /// 大文字と小文字を区別しない
        #[arg(short, long)]
        ignore_case: bool,
    },
    /// 単語の総数と種類の数を表示する
    Stats {
        /// 入力ファイル。省略すると標準入力を読む
        file: Option<PathBuf>,
    },
}

/// ファイルがあれば開き、なければ標準入力を返す
fn open_input(path: Option<&Path>) -> anyhow::Result<Box<dyn BufRead>> {
    match path {
        Some(path) => {
            let file =
                File::open(path).with_context(|| format!("{} を開けません", path.display()))?;
            Ok(Box::new(BufReader::new(file)))
        }
        None => Ok(Box::new(io::stdin().lock())),
    }
}

/// 空白で区切り、前後の記号を落とした単語ごとに数える
fn count_words(reader: impl BufRead, ignore_case: bool) -> io::Result<HashMap<String, u64>> {
    let mut counts = HashMap::new();
    for line in reader.lines() {
        let line = line?;
        let words = line
            .split_whitespace()
            .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()))
            .filter(|word| !word.is_empty());
        for word in words {
            let key = if ignore_case {
                word.to_lowercase()
            } else {
                word.to_string()
            };
            *counts.entry(key).or_insert(0) += 1;
        }
    }
    Ok(counts)
}

/// 多い順に n 件を取り出す。同じ回数なら単語の順
fn top_words(counts: &HashMap<String, u64>, n: usize) -> Vec<(&str, u64)> {
    let mut rows: Vec<(&str, u64)> = counts
        .iter()
        .map(|(word, count)| (word.as_str(), *count))
        .collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    rows.truncate(n);
    rows
}

/// サブコマンドを実行し、結果を out に書く
fn run(command: Command, out: &mut impl Write) -> anyhow::Result<()> {
    match command {
        Command::Top {
            file,
            top,
            ignore_case,
        } => {
            let reader = open_input(file.as_deref())?;
            let counts = count_words(reader, ignore_case)?;
            for (word, count) in top_words(&counts, top) {
                writeln!(out, "{count}\t{word}")?;
            }
        }
        Command::Stats { file } => {
            let reader = open_input(file.as_deref())?;
            let counts = count_words(reader, false)?;
            let total: u64 = counts.values().sum();
            writeln!(out, "total\t{total}")?;
            writeln!(out, "unique\t{}", counts.len())?;
        }
    }
    Ok(())
}

/// 出力先が先に閉じたことによる失敗かどうか
fn is_broken_pipe(error: &anyhow::Error) -> bool {
    error
        .downcast_ref::<io::Error>()
        .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe)
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match run(cli.command, &mut io::stdout().lock()) {
        // 読み手が先に閉じたときは、失敗にしない
        Err(error) if is_broken_pipe(&error) => Ok(()),
        result => result,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_without_punctuation() {
        let text = "To be, or not to be.";
        let counts = count_words(text.as_bytes(), false).unwrap();
        assert_eq!(counts.get("be"), Some(&2));
        assert_eq!(counts.get("To"), Some(&1));
        assert_eq!(counts.get("to"), Some(&1));
    }

    #[test]
    fn ignore_case_merges_words() {
        let counts = count_words("To to TO".as_bytes(), true).unwrap();
        assert_eq!(top_words(&counts, 10), vec![("to", 3)]);
    }

    #[test]
    fn ties_are_sorted_by_word() {
        let counts = count_words("b a c a".as_bytes(), false).unwrap();
        assert_eq!(top_words(&counts, 2), vec![("a", 2), ("b", 1)]);
    }

    #[test]
    fn stats_writes_to_any_writer() {
        let command = Command::Stats {
            file: Some(PathBuf::from("sample.txt")),
        };
        let mut out = Vec::new();
        run(command, &mut out).unwrap();
        assert!(String::from_utf8(out).unwrap().starts_with("total\t"));
    }
}
