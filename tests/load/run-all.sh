#!/bin/bash
set -e

echo "Running load tests for Solar System Packet Router..."
echo "=============================================="

echo ""
echo "[1/6] Health endpoint load test..."
k6 run tests/load/k6-health.js

echo ""
echo "[2/6] Auth login load test..."
k6 run tests/load/k6-auth-login.js

echo ""
echo "[3/6] Create packet load test..."
k6 run tests/load/k6-create-packet.js

echo ""
echo "[4/6] Compute route load test..."
k6 run tests/load/k6-compute-route.js

echo ""
echo "[5/6] Analytics query load test..."
k6 run tests/load/k6-analytics.js

echo ""
echo "[6/6] Mixed workload simulation..."
k6 run tests/load/k6-mixed-workload.js

echo ""
echo "=============================================="
echo "All load tests completed."
