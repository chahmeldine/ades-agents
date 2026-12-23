// Charge légère : l'API doit tenir dans ces seuils. Un seuil dépassé = CI rouge.
import http from "k6/http";
import { check, sleep } from "k6";

export const options = {
  stages: [{ duration: "10s", target: 20 }, { duration: "20s", target: 20 }, { duration: "5s", target: 0 }],
  thresholds: {
    http_req_failed: ["rate<0.01"],
    http_req_duration: ["p(95)<500"],
  },
};

const base = __ENV.BASE || "http://127.0.0.1:3000";
const headers = { "x-acrom-gate": "ci-gate", origin: base };

export default function () {
  for (const path of ["/api/health", "/api/busy", "/api/models", "/api/skills", "/api/ui/projects"]) {
    const r = http.get(base + path, { headers });
    check(r, { [`${path} 200`]: (x) => x.status === 200 });
  }
  sleep(0.2);
}
