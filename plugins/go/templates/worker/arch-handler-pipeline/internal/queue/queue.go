// Package queue defines the message queue contract and an in-memory implementation.
// Production deployments implement Queue over a broker (SQS, Pub/Sub, NATS, Postgres).
package queue

import (
	"context"
	"errors"
)

// Errors returned by queues.
var (
	// ErrClosed means the queue is closed and drained (Receive) or closed (publish).
	ErrClosed = errors.New("queue closed")
	// ErrFull means the queue is at capacity; the caller decides whether to back off or shed.
	ErrFull = errors.New("queue full")
)

// Message is one unit of work. ID is the idempotency key and must be stable across redeliveries.
type Message struct {
	ID      string
	Body    []byte
	Attempt int // delivery attempts so far, starting at 0
}

// DeadLetter is a message that will not be retried again.
type DeadLetter struct {
	Message Message
	Reason  string
}

// Queue is the consumer side of the broker.
type Queue interface {
	// Receive blocks for the next message. It returns ctx.Err() on cancellation and ErrClosed
	// once the queue is closed and empty.
	Receive(ctx context.Context) (Message, error)
	// Ack confirms the message was processed.
	Ack(ctx context.Context, m Message) error
	// Retry puts the message back with Attempt incremented.
	Retry(ctx context.Context, m Message) error
	// DeadLetter parks the message for inspection with the reason it failed.
	DeadLetter(ctx context.Context, m Message, reason string) error
}
