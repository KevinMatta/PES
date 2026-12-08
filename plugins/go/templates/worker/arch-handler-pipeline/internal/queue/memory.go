package queue

import (
	"context"
	"sync"
)

// Memory is a bounded in-memory Queue for tests and local runs.
type Memory struct {
	mu      sync.Mutex
	ch      chan Message
	closed  bool
	dead    []DeadLetter
	acked   int
	retried int
}

// NewMemory creates a queue holding at most capacity pending messages.
func NewMemory(capacity int) *Memory {
	return &Memory{ch: make(chan Message, capacity)}
}

// Publish adds a message without blocking; it returns ErrFull or ErrClosed.
func (q *Memory) Publish(m Message) error {
	q.mu.Lock()
	defer q.mu.Unlock()
	return q.enqueue(m)
}

// Close stops accepting messages; consumers drain what is left and then see ErrClosed.
func (q *Memory) Close() {
	q.mu.Lock()
	defer q.mu.Unlock()
	if !q.closed {
		q.closed = true
		close(q.ch)
	}
}

func (q *Memory) enqueue(m Message) error {
	if q.closed {
		return ErrClosed
	}
	select {
	case q.ch <- m:
		return nil
	default:
		return ErrFull
	}
}

// Receive implements Queue.
func (q *Memory) Receive(ctx context.Context) (Message, error) {
	select {
	case <-ctx.Done():
		return Message{}, ctx.Err()
	case m, ok := <-q.ch:
		if !ok {
			return Message{}, ErrClosed
		}
		return m, nil
	}
}

// Ack implements Queue.
func (q *Memory) Ack(_ context.Context, _ Message) error {
	q.mu.Lock()
	defer q.mu.Unlock()
	q.acked++
	return nil
}

// Retry implements Queue.
func (q *Memory) Retry(_ context.Context, m Message) error {
	q.mu.Lock()
	defer q.mu.Unlock()
	m.Attempt++
	if err := q.enqueue(m); err != nil {
		return err
	}
	q.retried++
	return nil
}

// DeadLetter implements Queue.
func (q *Memory) DeadLetter(_ context.Context, m Message, reason string) error {
	q.mu.Lock()
	defer q.mu.Unlock()
	q.dead = append(q.dead, DeadLetter{Message: m, Reason: reason})
	return nil
}

// DeadLetters returns a copy of the parked messages.
func (q *Memory) DeadLetters() []DeadLetter {
	q.mu.Lock()
	defer q.mu.Unlock()
	return append([]DeadLetter(nil), q.dead...)
}

// Acked returns how many messages were acknowledged.
func (q *Memory) Acked() int {
	q.mu.Lock()
	defer q.mu.Unlock()
	return q.acked
}
