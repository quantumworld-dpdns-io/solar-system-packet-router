import http from "k6/http";
import { check, sleep } from "k6";

export const options = {
  stages: [
    { duration: "30s", target: 50 },
    { duration: "1m", target: 50 },
    { duration: "30s", target: 0 },
  ],
  thresholds: {
    http_req_duration: ["p(95)<1000"],
    http_req_failed: ["rate<0.05"],
  },
};

export default function () {
  const payload = JSON.stringify({
    source_node: "earth",
    destination_node: "mars",
    payload: "dGVzdA==",
    priority: "normal",
    ttl_seconds: 86400,
  });

  const params = {
    headers: {
      "Content-Type": "application/json",
      Authorization: "Bearer test-token",
    },
  };

  const res = http.post("http://localhost/api/v1/packets", payload, params);
  check(res, {
    "status is 201": (r) => r.status === 201,
    "has packet id": (r) => JSON.parse(r.body).id !== undefined,
  });
  sleep(0.5);
}
