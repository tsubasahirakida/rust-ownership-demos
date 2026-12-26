package main

import (
	"fmt"
	"unicode/utf8"
)

func main() {
	for _, s := range []string{"Rust言語", "👨‍👩‍👧"} {
		fmt.Println(len(s), utf8.RuneCountInString(s))
	}
	s := "Rust言語"
	fmt.Println(s[4])
	fmt.Printf("%q\n", s[4:5])
}
