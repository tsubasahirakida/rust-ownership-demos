package main

import "fmt"

func main() {
	s := []int{72, 85, 90} // 長さ 3、容量 3
	first := &s[0]
	s = append(s, 60) // 容量が足りないので、別の配列にコピーされる
	s[0] = 100
	fmt.Println(*first, s[0])

	// range は、始めた時点の長さだけ回る
	numbers := []int{1, 2}
	for _, n := range numbers {
		numbers = append(numbers, n*10)
	}
	fmt.Println(numbers)
}
