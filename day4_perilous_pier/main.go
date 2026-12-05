package main

import (
	"fmt"
	"os"
	"strings"
)

func minInstructions(barcode string) int {
	n := len(barcode)

	for k := 1; k <= n; k++ {
		instructions := make([]byte, k)
		valid := true

		for i := 0; i < n; i++ {
			color := barcode[i]

			if color == '?' {
				continue
			}

			pos := i % k

			if instructions[pos] == 0 {
				instructions[pos] = color
			} else if instructions[pos] != color {
				valid = false
				break
			}
		}

		if valid {
			return k
		}
	}

	return n
}

func main() {
	raw, err := os.ReadFile("input.txt")
	if err != nil {
		panic(err)
	}

	total := 0

	for barcode := range strings.SplitSeq(strings.TrimSpace(string(raw)), "\n") {
		total += minInstructions(barcode)
	}

	fmt.Println(total)

	// second part
	barcode := strings.Join(strings.Fields(string(raw)), "")

	fmt.Println(minInstructions(barcode))
}

