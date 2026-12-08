// Package domain holds the business rules. It depends on nothing outside the standard library.
package domain

import (
	"context"
	"crypto/rand"
	"encoding/hex"
	"errors"
	"fmt"
)

// ErrNotFound is returned when an item does not exist.
var ErrNotFound = errors.New("item not found")

// Item is a stored item.
type Item struct {
	ID       string `json:"id"`
	Name     string `json:"name"`
	Quantity int    `json:"quantity"`
}

// NewItem is the validated input for creating an item.
type NewItem struct {
	Name     string
	Quantity int
}

// Repository persists items. Implementations must honour ctx cancellation.
type Repository interface {
	Create(ctx context.Context, item Item) error
	Get(ctx context.Context, id string) (Item, error)
}

// Service implements the item use cases.
type Service struct {
	repo  Repository
	newID func() (string, error)
}

// NewService builds a Service; newID is injected so tests are deterministic.
func NewService(repo Repository, newID func() (string, error)) *Service {
	return &Service{repo: repo, newID: newID}
}

// Create stores a new item and returns it with its generated id.
func (s *Service) Create(ctx context.Context, in NewItem) (Item, error) {
	id, err := s.newID()
	if err != nil {
		return Item{}, fmt.Errorf("generate id: %w", err)
	}
	item := Item{ID: id, Name: in.Name, Quantity: in.Quantity}
	if err := s.repo.Create(ctx, item); err != nil {
		return Item{}, fmt.Errorf("create item: %w", err)
	}
	return item, nil
}

// Get returns the item with the given id, or ErrNotFound.
func (s *Service) Get(ctx context.Context, id string) (Item, error) {
	item, err := s.repo.Get(ctx, id)
	if err != nil {
		return Item{}, fmt.Errorf("get item: %w", err)
	}
	return item, nil
}

// RandomID returns 128 random bits as lower-case hex.
func RandomID() (string, error) {
	var raw [16]byte
	if _, err := rand.Read(raw[:]); err != nil {
		return "", err
	}
	return hex.EncodeToString(raw[:]), nil
}
