package main

import (
	"fmt"
	"os"
)

func getData() {
	fmt.Println("Reading file")
	fileName := "d5.txt"
	data, err := os.ReadFile(fileName)
	if err != nil {
		panic(err)
	}

	fmt.Println("file name " + fileName)
	fmt.Printf("file size %d\n", len(data))
	fmt.Printf("file content : %s\n", data)

}

func main() {
	getData()
}