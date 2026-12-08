// Package output is the only place that renders results to a stream.
package output

import (
	"encoding/json"
	"io"
)

// Line writes text followed by a newline.
func Line(w io.Writer, text string) error {
	_, err := io.WriteString(w, text+"\n")
	return err
}

// JSON writes v as one JSON document followed by a newline.
func JSON(w io.Writer, v any) error {
	return json.NewEncoder(w).Encode(v)
}
