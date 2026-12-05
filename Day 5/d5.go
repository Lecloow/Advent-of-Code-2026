package main

import (
	"fmt"
	"os"
	"strings"
	"strconv"
)

func getData() []string {
	fileName := "d5.txt"
	data, err := os.ReadFile(fileName)
	if err != nil {
		panic(err)
	}

	tableau := strings.Fields(string(data))
	
	return tableau
}

func switchPart1(actualValue int, instruction string) int {
	switch instruction {
	case "[5]":
		if actualValue == 0 {
			return 5
		} else {
			return 10* actualValue + 5
		}
		
	case "[*6]":
		return actualValue * 6
		
	case "[1->9]":
		value := strconv.Itoa(actualValue)
		result := strings.ReplaceAll(value, "1", "9")
		resultat, _ := strconv.Atoi(result)
		return resultat

	case "[oct]":
		value := strconv.FormatInt(int64(actualValue), 8)
	    result, _ := strconv.Atoi(value)
	    return result
		
	case "[/3]":
		return actualValue / 3
		
	case "[3]":
		if actualValue == 0 {
			return 3
		} else {
			return 10* actualValue + 3
		}
		
	case "[*7]":
		return actualValue * 7
		
	case "[bksp]":
		return actualValue / 10
		
	case "[0->9]":
		value := strconv.Itoa(actualValue)
		result := strings.ReplaceAll(value, "0", "9")
		resultat, _ := strconv.Atoi(result)
		return resultat
		
	default:
		return actualValue
	}
}

func switchPart2(actualValue int, instruction string) int {
    result := switchPart1(actualValue, instruction)

    if result >= 10000 {
        return actualValue
    }

    return result
}

func part1(data []string) int {
	seen := make(map[int]bool)
	total := 0
	for _, i := range data {
		for _, j := range data {
			for _, d := range data {
				t := switchPart1(0, i)
				t = switchPart1(t, j)
				t = switchPart1(t, d)

				if !seen[t] {
				    total += t
				    seen[t] = true
				}
			}
		}
	}

	return total
}

func part2(data []string) int {
    seen := make(map[int]bool)
    seen[0] = true

    queue := []int{0}
    total := 0

    for len(queue) > 0 {
        current := queue[0]
        queue = queue[1:]

        for _, instruction := range data {
            t := switchPart2(current, instruction)

            if !seen[t] {
                seen[t] = true
                total += t
                queue = append(queue, t)
            }
        }
    }

    return total
}

func main() {
	data := getData()
	fmt.Printf("Tableau : %q\n", data)
	part1 := part1(data)
	fmt.Printf("Part1: %d\n", part1)
	part2 := part2(data)
	fmt.Printf("Part2: %d\n", part2)
}
