package crypto_test

import (
	"testing"

	"github.com/quantumworld-dpdns-io/solar-system-packet-router/services/auth/internal/crypto"
)

func TestGeneratePQCKeyPair(t *testing.T) {
	keys, err := crypto.GeneratePQCKeyPair()
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if keys == nil {
		t.Fatal("expected non-nil keys")
	}
	if keys.Algorithm != "Kyber512" {
		t.Errorf("expected algorithm Kyber512, got %s", keys.Algorithm)
	}
	if len(keys.PublicKey) == 0 {
		t.Error("expected non-empty public key")
	}
	if len(keys.PrivateKey) == 0 {
		t.Error("expected non-empty private key")
	}
}
