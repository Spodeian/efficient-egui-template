import { existsSync } from "node:fs";
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

// egui draws to a <canvas>; egui-web-accesskit mirrors its widgets into an invisible ARIA tree,
// which is what screen readers read and what these tests drive. A test that cannot find a widget
// by role and name has found an accessibility bug. The tree is transparent and lets the mouse
// through to the canvas, so controls are activated the way assistive technology does it: a DOM
// click event (`press`), not a mouse click at a position.

// With the kit's xtask the app is at /app/ with static pages around it; without, it is the site.
const hasPages = existsSync("../crates/xtask");
const APP = hasPages ? "/app/" : "/";

/** Activates a control like a screen reader does. */
async function press(page: Page, role: "button" | "checkbox", name: string | RegExp) {
  await page.getByRole(role, { name }).first().dispatchEvent("click");
}

/** Waits until egui has run its first frame and published the accessibility tree. */
async function ready(page: Page) {
  await expect(page.getByRole("application", { name: "Application" })).toBeVisible();
  await expect(page.getByRole("button", { name: /Add Item/ })).toBeVisible();
}

// Every test fails if its page logged an error: wasm panics show up here first.
let errors: string[] = [];
test.beforeEach(async ({ page }) => {
  errors = [];
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });
  page.on("pageerror", (error) => errors.push(error.message));
});
test.afterEach(() => {
  expect(errors).toEqual([]);
});

test("the app starts and exposes its widgets to assistive technology", async ({ page }) => {
  await page.goto(APP);
  await ready(page);
  await expect(page.getByRole("progressbar")).toHaveAccessibleName(/Task completion progress/);
  await expect(page.getByRole("button", { name: /Dashboard/ })).toHaveAttribute("aria-pressed", "true");
});

test("an item can be added through the accessibility tree", async ({ page }) => {
  await page.goto(APP);
  await ready(page);
  const title = `E2E item ${Date.now()}`;

  // Screen readers edit the accessible <input> directly; egui picks up its value.
  await page.getByRole("textbox", { name: "Item title..." }).fill(title);
  await press(page, "button", /Add Item/);

  await expect(page.getByText(title)).toBeVisible();
});

test("navigation switches pages", async ({ page }) => {
  await page.goto(APP);
  await ready(page);
  await press(page, "button", /Analytics/);
  await expect(page.getByRole("button", { name: /Analytics/ }).first()).toHaveAttribute(
    "aria-pressed",
    "true",
  );
});

test("the accessibility tree has no detectable WCAG 2 A/AA violations", async ({ page }) => {
  await page.goto(APP);
  await ready(page);
  // The canvas pixels are not inspectable; axe checks the ARIA tree screen readers read.
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa"])
    // eframe's own hidden text-input helper (IME and mobile keyboards), not part of the app.
    .exclude("input[autocapitalize='off']:not([data-accesskit-id])")
    .analyze();
  expect(results.violations).toEqual([]);
});

test("a display choice is stored where the static pages read it", async ({ page }) => {
  await page.goto(APP);
  await ready(page);
  await press(page, "button", /Display/);
  await page.getByRole("radio", { name: "Light", exact: true }).dispatchEvent("click");
  await expect
    .poll(() => page.evaluate(() => localStorage.getItem("egui-template.prefs")))
    .toContain("light");
});

test("the static pages are real, accessible pages", async ({ page }) => {
  test.skip(!hasPages, "no static pages");
  for (const path of ["/", "/about", "/help", "/privacy"]) {
    await page.goto(path);
    await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
    const results = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa"]).analyze();
    expect(results.violations, path).toEqual([]);
  }
});

test("a share link to the old address opens the app", async ({ page }) => {
  test.skip(!hasPages, "the app is at the old address");
  await page.goto("/#state=not-a-real-state");
  await expect(page).toHaveURL(/\/app\/#state=not-a-real-state$/);
  await ready(page);
});

test("data saved by the old store is moved into the new one", async ({ page }) => {
  // A page of the same origin that does not run the app, to seed what an old version left.
  await page.goto("/favicon.svg");
  await page.evaluate(async () => {
    const old = JSON.stringify({
      schema_version: 1,
      collection: { items: [{ id: "old-1", title: "Kept from before", description: "", priority: "High", completed: false, created_at: 0 }] },
      config: {},
    });
    const db = await new Promise<IDBDatabase>((resolve, reject) => {
      const request = indexedDB.open("spodeian-egui-template", 1);
      request.onupgradeneeded = () => request.result.createObjectStore("state");
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    await new Promise<void>((resolve, reject) => {
      const tx = db.transaction("state", "readwrite");
      tx.objectStore("state").put(new TextEncoder().encode(old), "serverless_template_app_state");
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error);
    });
    db.close();
  });

  await page.goto(APP);
  await ready(page);
  await expect(page.getByText("Kept from before").first()).toBeAttached();
  // The new store gets a copy; core keeps the old one until the app's data is reset.
  const saved = () =>
    page.evaluate(
      () =>
        new Promise<string>((resolve, reject) => {
          const open = indexedDB.open("egui-template.state");
          open.onerror = () => reject(open.error);
          open.onsuccess = () => {
            const get = open.result.transaction("state").objectStore("state").get("primary");
            get.onsuccess = () => resolve(new TextDecoder().decode(get.result));
            get.onerror = () => reject(get.error);
          };
        }),
    );
  await expect.poll(saved).toContain("Kept from before");
  expect(await page.evaluate(async () => (await indexedDB.databases()).map((d) => d.name))).toContain(
    "spodeian-egui-template",
  );
});
