package worker

import "sync"

// Claims records which message ids are processed or in flight so redeliveries are dropped.
// Replace it with a durable store (database unique key, Redis SET NX) in production.
type Claims interface {
	// Claim returns true if id was not claimed before.
	Claim(id string) bool
	// Release gives the claim back after a failed attempt so a retry can run.
	Release(id string)
}

// MemoryClaims is a concurrency-safe in-memory Claims.
type MemoryClaims struct {
	mu   sync.Mutex
	seen map[string]struct{}
}

// NewMemoryClaims returns an empty claim set.
func NewMemoryClaims() *MemoryClaims {
	return &MemoryClaims{seen: make(map[string]struct{})}
}

// Claim implements Claims.
func (c *MemoryClaims) Claim(id string) bool {
	c.mu.Lock()
	defer c.mu.Unlock()
	if _, dup := c.seen[id]; dup {
		return false
	}
	c.seen[id] = struct{}{}
	return true
}

// Release implements Claims.
func (c *MemoryClaims) Release(id string) {
	c.mu.Lock()
	defer c.mu.Unlock()
	delete(c.seen, id)
}
