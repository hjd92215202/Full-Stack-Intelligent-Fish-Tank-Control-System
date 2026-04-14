#!/bin/bash

# Generate test certificates for Fish Tank Tunnel
# Usage: ./generate.sh

set -e

CERT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DAYS=365

echo "Generating Fish Tank Tunnel certificates..."

# Generate CA private key
openssl genrsa -out "$CERT_DIR/ca.key" 2048

# Generate CA certificate
openssl req -new -x509 -days $DAYS -key "$CERT_DIR/ca.key" -out "$CERT_DIR/ca.crt" \
  -subj "/C=US/ST=State/L=City/O=FishTank/CN=FishTank-CA"

echo "✓ CA certificate generated"

# Generate Hub private key
openssl genrsa -out "$CERT_DIR/hub.key" 2048

# Generate Hub CSR
openssl req -new -key "$CERT_DIR/hub.key" -out "$CERT_DIR/hub.csr" \
  -subj "/C=US/ST=State/L=City/O=FishTank/CN=hub.fishtank.local"

# Sign Hub certificate with CA
openssl x509 -req -days $DAYS -in "$CERT_DIR/hub.csr" \
  -CA "$CERT_DIR/ca.crt" -CAkey "$CERT_DIR/ca.key" -CAcreateserial \
  -out "$CERT_DIR/hub.crt"

rm "$CERT_DIR/hub.csr"
echo "✓ Hub certificate generated"

# Generate Agent private key
openssl genrsa -out "$CERT_DIR/agent.key" 2048

# Generate Agent CSR
openssl req -new -key "$CERT_DIR/agent.key" -out "$CERT_DIR/agent.csr" \
  -subj "/C=US/ST=State/L=City/O=FishTank/CN=agent.fishtank.local"

# Sign Agent certificate with CA
openssl x509 -req -days $DAYS -in "$CERT_DIR/agent.csr" \
  -CA "$CERT_DIR/ca.crt" -CAkey "$CERT_DIR/ca.key" -CAcreateserial \
  -out "$CERT_DIR/agent.crt"

rm "$CERT_DIR/agent.csr"
echo "✓ Agent certificate generated"

# Convert keys to PKCS8 format (required by rustls)
openssl pkcs8 -topk8 -inform PEM -outform PEM -in "$CERT_DIR/hub.key" -out "$CERT_DIR/hub.key.pkcs8" -nocrypt
mv "$CERT_DIR/hub.key.pkcs8" "$CERT_DIR/hub.key"

openssl pkcs8 -topk8 -inform PEM -outform PEM -in "$CERT_DIR/agent.key" -out "$CERT_DIR/agent.key.pkcs8" -nocrypt
mv "$CERT_DIR/agent.key.pkcs8" "$CERT_DIR/agent.key"

echo "✓ Keys converted to PKCS8 format"

echo ""
echo "✅ All certificates generated successfully!"
echo ""
echo "Files created:"
echo "  - ca.crt (CA certificate)"
echo "  - hub.crt (Hub certificate)"
echo "  - hub.key (Hub private key)"
echo "  - agent.crt (Agent certificate)"
echo "  - agent.key (Agent private key)"
