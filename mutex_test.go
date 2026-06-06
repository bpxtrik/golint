package main

import "sync"

type CounterBad struct {
	sync.Mutex // Bad: Embedded
	Count      int
}

type RWCounterBad struct {
	sync.RWMutex // Bad: Embedded
	Count        int
}

type CounterGood struct {
	mu    sync.Mutex // Good: Named field
	Count int
}

func main() {
	c := CounterBad{}
	c.Lock() // Exposed!
	c.Unlock()
}
