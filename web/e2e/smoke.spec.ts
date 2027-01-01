import { expect, test } from "@playwright/test";

test("loads the sample, solves it and shows the result", async ({ page }) => {
    await page.goto("./");

    const solve = page.getByRole("button", { name: "Solve" });
    await expect(solve).toBeDisabled();

    await page.getByRole("button", { name: "Load sample" }).click();
    await solve.click();

    const table = page.getByRole("table", { name: "Lineup and casting" });
    await expect(table).toBeVisible({ timeout: 20_000 });

    // One row per dancer
    await expect(table.getByRole("rowheader")).toHaveCount(28);
    await expect(table.getByRole("rowheader", { name: "Vallie Bulow" })).toBeVisible();

    // The order is up to the solver, so check that dances are present, not where they are
    await expect(table.getByRole("columnheader", { name: "Hopak" })).toBeVisible();
    await expect(table.getByRole("columnheader", { name: "Marinera" })).toBeVisible();

    // Every cast size in the sample is exact, so the total is fixed: 245 places
    await expect(table.getByRole("cell", { name: "X", exact: true })).toHaveCount(245);
});
