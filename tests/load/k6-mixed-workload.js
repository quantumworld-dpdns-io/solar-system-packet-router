import http from "k6/http";
import { check, sleep } from "k6";

export const options = {
  stages: [
    { duration: "1m", target: 50 },
    { duration: "2m", target: 100 },
    { duration: "1m", target: 50 },
    { duration: "30s", target: 0 },
  ],
  thresholds: {
    http_req_duration: ["p(95)<2000"],
    http_req_failed: ["rate<0.05"],
  },
};

const ENDPOINTS = [
  { method: "GET", url: "http://localhost/health" },
  {
    method: "POST",
    url: "http://localhost/api/v1/auth/login",
    body: JSON.stringify({ username: "user", password: "pass" }),
  },
  {
    method: "GET",
    url: "http://localhost/api/v1/routes/compute?source_node=earth&destination_node=mars",
  },
  {
    method: "POST",
    url: "http://localhost/api/v1/packets",
    body: JSON.stringify({
      source_node: "earth",
      destination_node: "mars",
      payload: "dGVzdA==",
    }),
  },
  { method: "GET", url: "http://localhost/api/v1/analytics/delivery-stats" },
];

export default function () {
  const endpoint = ENDPOINTS[Math.floor(Math.random() * ENDPOINTS.length)];
  const params = {
    headers: {
      "Content-Type": "application/json",
      Authorization: "Bearer test-token",
    },
  };

  let res;
  if (endpoint.method === "GET") {
    res = http.get(endpoint.url, params);
  } else {
    res = http.post(endpoint.url, endpoint.body, params);
  }

  check(res, {
    "status is not 5xx": (r) => r.status < 500,
  });
  sleep(0.2);
}
