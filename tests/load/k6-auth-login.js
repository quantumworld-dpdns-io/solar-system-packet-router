import http from "k6/http";
import { check, sleep } from "k6";

export const options = {
  stages: [
    { duration: "30s", target: 100 },
    { duration: "1m", target: 100 },
    { duration: "30s", target: 0 },
  ],
  thresholds: {
    http_req_duration: ["p(95)<500"],
  },
};

export default function () {
  const payload = JSON.stringify({
    username: "loadtest-user",
    password: "loadtest-pass",
  });

  const params = {
    headers: { "Content-Type": "application/json" },
  };

  const res = http.post(
    "http://localhost/api/v1/auth/login",
    payload,
    params
  );
  check(res, {
    "status is 200": (r) => r.status === 200,
    "has token": (r) => JSON.parse(r.body).access_token !== undefined,
  });
  sleep(0.1);
}
