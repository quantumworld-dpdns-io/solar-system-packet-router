package main

import (
	"log"
	"os"

	"github.com/quantumworld-dpdns-io/solar-system-packet-router/services/auth/internal/config"
	"github.com/quantumworld-dpdns-io/solar-system-packet-router/services/auth/internal/handler"
)

func main() {
	cfg := config.Load()

	log.Printf("Starting Auth service on %s", cfg.BindAddr)

	router := handler.SetupRouter(cfg)

	if err := router.Run(cfg.BindAddr); err != nil {
		log.Fatalf("Failed to start server: %v", err)
		os.Exit(1)
	}
}
