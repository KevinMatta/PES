package handler

import (
	"context"
	"sync"
)

// MemoryLedger keeps recorded orders in memory (the demo and test sink).
type MemoryLedger struct {
	mu     sync.Mutex
	orders map[string]int64
}

// NewMemoryLedger returns an empty ledger.
func NewMemoryLedger() *MemoryLedger {
	return &MemoryLedger{orders: make(map[string]int64)}
}

// Record stores the order amount, overwriting a previous record for the same id (idempotent).
func (l *MemoryLedger) Record(ctx context.Context, orderID string, amountCents int64) error {
	if err := ctx.Err(); err != nil {
		return err
	}
	l.mu.Lock()
	defer l.mu.Unlock()
	l.orders[orderID] = amountCents
	return nil
}

// Total returns the sum of all recorded amounts and the number of orders.
func (l *MemoryLedger) Total() (cents int64, orders int) {
	l.mu.Lock()
	defer l.mu.Unlock()
	for _, amount := range l.orders {
		cents += amount
	}
	return cents, len(l.orders)
}
