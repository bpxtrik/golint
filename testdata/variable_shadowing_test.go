package main

import "fmt"

var x = 10

func var_shadow() {
    fmt.Println(x)

    x := 20 // shadow global x

    if true {
        x := 30 // shadow function x
        fmt.Println(x)
    }

    var y = 5
    {
        var y = 6 // shadow outer y
        fmt.Println(y)
    }

	z := 5
	{
		z := 6
	}
}
