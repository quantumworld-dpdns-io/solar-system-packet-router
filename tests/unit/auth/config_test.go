package config_test

import (
	"os"
	"testing"

	"github.com/quantumworld-dpdns-io/solar-system-packet-router/services/auth/internal/config"
)

func TestConfigLoadDefaults(t *testing.T) {
	os.Unsetenv("AUTH_BIND_ADDR")
	os.Unsetenv("JWT_SECRET")
	os.Unsetenv("PQC_ENABLED")

	cfg := config.Load()

	if cfg.BindAddr != ":8085" {
		t.Errorf("expected default bind addr :8085, got %s", cfg.BindAddr)
	}
	if cfg.JWTExpiryHours != 24 {
		t.Errorf("expected default expiry 24, got %d", cfg.JWTExpiryHours)
	}
	if cfg.PQCEnabled != false {
		t.Error("expected PQC disabled by default")
	}
}

func TestConfigLoadCustomEnv(t *testing.T) {
	os.Setenv("AUTH_BIND_ADDR", ":9090")
	os.Setenv("JWT_SECRET", "custom-secret")
	os.Setenv("PQC_ENABLED", "true")
	defer os.Unsetenv("AUTH_BIND_ADDR")
	defer os.Unsetenv("JWT_SECRET")
	defer os.Unsetenv("PQC_ENABLED")

	cfg := config.Load()

	if cfg.BindAddr != ":9090" {
		t.Errorf("expected bind addr :9090, got %s", cfg.BindAddr)
	}
	if cfg.JWTSecret != "custom-secret" {
		t.Errorf("expected JWT secret custom-secret, got %s", cfg.JWTSecret)
	}
	if cfg.PQCEnabled != true {
		t.Error("expected PQC enabled")
	}
}
