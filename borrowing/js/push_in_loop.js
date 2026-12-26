// for...of は、回している途中で追加した要素も回る
const numbers = [1, 2];
for (const n of numbers) {
  if (numbers.length < 6) {
    numbers.push(n * 10);
  }
}
console.log(numbers);
