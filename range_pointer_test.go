package main

type Customer struct {
	ID      string
	Balance float64
}

type Store struct {
	m map[string]*Customer
}

func (s *Store) storeCustomersBad(customers []Customer) {
	for _, customer := range customers {
		// Bad: &customer always points to the same loop variable;
		// all map entries end up referencing the last element.
		s.m[customer.ID] = &customer
	}
}

func (s *Store) storeCustomersAlsoBad(customers []Customer) {
	results := make([]*Customer, 0, len(customers))
	for _, customer := range customers {
		// Bad: same issue when collecting into a slice.
		results = append(results, &customer)
	}
	_ = results
}

func (s *Store) storeCustomersGoodLocalCopy(customers []Customer) {
	for _, customer := range customers {
		// Good: c is a fresh variable each iteration with a unique address.
		c := customer
		s.m[c.ID] = &c
	}
}

func (s *Store) storeCustomersGoodIndex(customers []Customer) {
	for i := range customers {
		// Good: &customers[i] is the address of the actual slice element.
		s.m[customers[i].ID] = &customers[i]
	}
}
