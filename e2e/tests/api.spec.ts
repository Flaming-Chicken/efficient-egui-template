import { existsSync } from "node:fs";
import { expect, test } from "@playwright/test";

// The API is optional (include_api): these tests only run when crates/api exists.
test.skip(!existsSync("../crates/api"), "no API in this project");

// Contract checks through the real Worker runtime. Edge cases live in the fast Rust tests
// (crates/api/tests); here we only prove the deployed wiring works.
test("health answers with the build version", async ({ request }) => {
  const response = await request.get("/api/health");
  expect(response.status()).toBe(200);
  expect(response.headers()["cache-control"]).toBe("no-store");
  const body = await response.json();
  expect(body.status).toBe("ok");
  expect(body.version).toMatch(/^\d+\.\d+\.\d+/);
});

test("summary computes figures for a posted collection", async ({ request }) => {
  const response = await request.post("/api/items/summary", {
    data: {
      items: [
        { id: "a", title: "One", description: "", priority: "High", completed: false },
        { id: "b", title: "Two", description: "", priority: "Low", completed: true },
      ],
    },
  });
  expect(response.status()).toBe(200);
  expect(await response.json()).toMatchObject({ total: 2, completed: 1, pending: 1 });
});

test("invalid input gets an RFC 9457 problem", async ({ request }) => {
  const response = await request.post("/api/items/summary", { data: { items: [{ id: 1 }] } });
  expect(response.status()).toBe(422);
  expect(response.headers()["content-type"]).toContain("application/problem+json");
  expect((await response.json()).status).toBe(422);
});

test("static pages never reach the Worker", async ({ request }) => {
  const response = await request.get("/");
  expect(response.headers()["cache-control"]).not.toBe("no-store");
});
