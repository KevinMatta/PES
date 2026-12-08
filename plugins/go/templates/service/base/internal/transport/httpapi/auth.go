package httpapi

import (
	"crypto/sha256"
	"crypto/subtle"
	"log/slog"
	"net/http"
	"strings"
)

// authenticate denies by default: every request needs a valid bearer token unless it is
// listed in isPublic. Unknown routes are rejected with 401 before routing, and an empty
// configured token matches nothing.
func authenticate(logger *slog.Logger, token string, next http.Handler) http.Handler {
	want := sha256.Sum256([]byte(token))
	configured := token != ""
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if isPublic(r) {
			next.ServeHTTP(w, r)
			return
		}
		got, ok := bearerToken(r.Header.Get("Authorization"))
		have := sha256.Sum256([]byte(got))
		if !configured || !ok || subtle.ConstantTimeCompare(have[:], want[:]) != 1 {
			w.Header().Set("WWW-Authenticate", `Bearer realm="api"`)
			if err := writeProblem(w, Problem{Type: "about:blank", Title: "Unauthorized",
				Status: http.StatusUnauthorized, Detail: "A valid bearer token is required."}); err != nil {
				logger.Warn("write problem failed", "error", err)
			}
			return
		}
		next.ServeHTTP(w, r)
	})
}

// isPublic lists the only routes reachable without credentials.
func isPublic(r *http.Request) bool {
	return r.Method == http.MethodGet && r.URL.Path == "/health"
}

func bearerToken(header string) (string, bool) {
	const prefix = "Bearer "
	if len(header) <= len(prefix) || !strings.EqualFold(header[:len(prefix)], prefix) {
		return "", false
	}
	return header[len(prefix):], true
}
