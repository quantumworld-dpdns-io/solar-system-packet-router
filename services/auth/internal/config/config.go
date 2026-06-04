package config

import "os"

type Config struct {
	BindAddr       string
	JWTSecret      string
	JWTExpiryHours int
	PQCEnabled     bool
}

func Load() *Config {
	return &Config{
		BindAddr:       getEnv("AUTH_BIND_ADDR", ":8085"),
		JWTSecret:      getEnv("JWT_SECRET", "change-me-in-production"),
		JWTExpiryHours: 24,
		PQCEnabled:     getEnv("PQC_ENABLED", "false") == "true",
	}
}

func getEnv(key, fallback string) string {
	if val := os.Getenv(key); val != "" {
		return val
	}
	return fallback
}
