// Package config reads and validates configuration from the environment.
package config

import (
	"errors"
	"fmt"
	"log/slog"
	"time"
)

const minTokenLength = 16

// Config is the validated runtime configuration.
type Config struct {
	Addr            string
	Token           string
	LogLevel        slog.Level
	ShutdownTimeout time.Duration
}

// Load reads configuration through getenv (os.Getenv in production). API_TOKEN is required:
// the service refuses to start without credentials rather than running open.
func Load(getenv func(string) string) (Config, error) {
	cfg := Config{
		Addr:            valueOr(getenv("ADDR"), ":8080"),
		Token:           getenv("API_TOKEN"),
		ShutdownTimeout: 10 * time.Second,
	}
	if len(cfg.Token) < minTokenLength {
		return Config{}, fmt.Errorf("API_TOKEN must be set to at least %d characters", minTokenLength)
	}
	if raw := getenv("LOG_LEVEL"); raw != "" {
		if err := cfg.LogLevel.UnmarshalText([]byte(raw)); err != nil {
			return Config{}, fmt.Errorf("LOG_LEVEL: %w", err)
		}
	}
	if raw := getenv("SHUTDOWN_TIMEOUT"); raw != "" {
		timeout, err := time.ParseDuration(raw)
		if err != nil || timeout <= 0 {
			return Config{}, errors.New("SHUTDOWN_TIMEOUT must be a positive duration such as 10s")
		}
		cfg.ShutdownTimeout = timeout
	}
	return cfg, nil
}

func valueOr(value, fallback string) string {
	if value == "" {
		return fallback
	}
	return value
}
