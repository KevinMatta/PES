package httpapi

import "net/http"

var healthBody = []byte(`{"status":"ok"}` + "\n")

// health is a liveness probe; it is the only unauthenticated route.
func (a *api) health(w http.ResponseWriter, _ *http.Request) {
	w.Header().Set("Content-Type", "application/json")
	if _, err := w.Write(healthBody); err != nil {
		a.logger.Warn("write health response failed", "error", err)
	}
}
