package main

import "fmt"

func main() {
    x := 5
    
    if x > 0 {
    }
    
    if x < 10 {
        fmt.Println("x is less than 10")
    }
    
    for i := 0; i < 10; i++ {
    }
    
    for i := 0; i < 5; i++ {
        fmt.Println(i)
    }
}

func emptyFunction() {
}

func nonEmptyFunction() {
    fmt.Println("Hello")
}
