import { expect, type Locator, type Page, test } from "@playwright/test";

// Each test gets a fresh context, so localStorage has no pm.menu or pm.menu.groups at its start.
const LABELS = ["聊天", "待办清单", "Sprint 看板", "时间线", "工作流", "首页", "知识", "代码", "搜索", "成员", "燃尽图", "燃起图", "新增与完成", "累积流量图", "退回分析", "停留过久", "估算准不准", "负荷与瓶颈", "关键路径", "工作分解", "成本", "测试机"];
const PARENTS = ["工作", "知识", "团队", "报表"];
const REPORTS = LABELS.slice(10);

const frame = (page: Page) => page.locator(".frame");
const aside = (page: Page) => page.locator(".frame > aside");
const toggle = (page: Page) => page.locator(".menu-toggle");
const brandLink = (page: Page) => page.locator(".frame > aside .brand");
const nav = (page: Page) => page.locator("#main-menu");
const navParent = (page: Page, label: string) => nav(page).getByRole("button", { name: label, exact: true });

async function board(page: Page) {
  await page.goto("/board");
  await expect(page.getByRole("region", { name: "T0001" })).toBeVisible();
}

async function labelBoxes(page: Page) {
  return page.locator(".frame > aside .label").evaluateAll((els) =>
    els.map((e) => {
      const r = e.getBoundingClientRect();
      const s = getComputedStyle(e);
      return { w: r.width, h: r.height, display: s.display, overflow: s.overflow, clipPath: s.clipPath };
    }),
  );
}

async function labelsClipped(page: Page) {
  const boxes = await labelBoxes(page);
  expect(boxes).toHaveLength(27);
  for (const b of boxes) {
    expect(b.w).toBe(1);
    expect(b.h).toBe(1);
    expect(b.display).not.toBe("none");
    expect(b.overflow).toBe("hidden");
    expect(b.clipPath).toContain("inset(50%)");
  }
}

async function labelsShown(page: Page) {
  const boxes = await labelBoxes(page);
  expect(boxes).toHaveLength(27);
  for (const b of boxes) expect(b.w).toBeGreaterThan(1);
  for (const label of await page.locator(".frame > aside .label").all()) await expect(label).toBeVisible();
}

test("the menu folds to a 56 px column: every icon visible, every label clipped 1x1 with its link still named, focus on the toggle", async ({ page }) => {
  await board(page);
  const t = toggle(page);
  await expect(page.getByRole("button", { name: "折叠侧边栏", exact: true })).toBeVisible();
  await t.click();
  await expect(frame(page)).toHaveClass(/folded/);
  expect((await aside(page).boundingBox())?.width).toBe(56);
  const icons = nav(page).locator("svg.icon");
  await expect(icons).toHaveCount(26);
  for (const icon of await icons.all()) await expect(icon).toBeVisible();
  const carets = nav(page).locator("svg.caret");
  await expect(carets).toHaveCount(4);
  for (const caret of await carets.all()) await expect(caret).toBeVisible();
  await labelsClipped(page);
  for (const label of LABELS) await expect(nav(page).getByRole("link", { name: label, exact: true })).toBeVisible();
  for (const label of PARENTS) {
    const p = navParent(page, label);
    await expect(p).toBeVisible();
    await expect(p.locator("svg.icon")).toBeVisible();
    await expect(p.locator("svg.caret")).toBeVisible();
    const box = await p.locator(".label").boundingBox();
    expect(box).not.toBeNull();
    expect(box!.width).toBe(1);
    expect(box!.height).toBe(1);
  }
  await expect(t).toBeFocused();
  await expect(t).toHaveAttribute("aria-expanded", "false");
});

test("unfolding returns to 190 px with visible labels and hidden child icons, focus on the toggle", async ({ page }) => {
  await board(page);
  const t = toggle(page);
  await t.click();
  await expect(frame(page)).toHaveClass(/folded/);
  await t.click();
  await expect(frame(page)).not.toHaveClass(/folded/);
  expect((await aside(page).boundingBox())?.width).toBe(190);
  await labelsShown(page);
  const childIcons = nav(page).locator("a.under svg.icon");
  await expect(childIcons).toHaveCount(21);
  for (const icon of await childIcons.all()) await expect(icon).toHaveCSS("display", "none");
  await expect(t).toBeFocused();
  await expect(t).toHaveAttribute("aria-expanded", "true");
});

test("the stored choice survives a reload and a new tab, and open is stored too", async ({ page, context }) => {
  await board(page);
  await toggle(page).click();
  await expect(frame(page)).toHaveClass(/folded/);
  await page.reload();
  await expect(page.getByRole("region", { name: "T0001" })).toBeVisible();
  await expect(frame(page)).toHaveClass(/folded/);
  expect((await aside(page).boundingBox())?.width).toBe(56);
  const second = await context.newPage();
  await board(second);
  await expect(frame(second)).toHaveClass(/folded/);
  expect((await aside(second).boundingBox())?.width).toBe(56);
  await toggle(page).click();
  await expect(frame(page)).not.toHaveClass(/folded/);
  expect(await page.evaluate(() => localStorage.getItem("pm.menu"))).toBe("open");
  await page.reload();
  await expect(page.getByRole("region", { name: "T0001" })).toBeVisible();
  await expect(frame(page)).not.toHaveClass(/folded/);
  expect((await aside(page).boundingBox())?.width).toBe(190);
  await second.close();
});

async function cssVar(page: Page, name: string) {
  return page.evaluate((n) => {
    const probe = document.createElement("span");
    probe.style.color = `var(${n})`;
    document.body.appendChild(probe);
    const c = getComputedStyle(probe).color;
    probe.remove();
    return c;
  }, name);
}

async function expectOutline(page: Page, locator: Locator) {
  const acc = await cssVar(page, "--acc");
  const s = await locator.evaluate((el) => {
    const c = getComputedStyle(el);
    return { style: c.outlineStyle, width: c.outlineWidth, offset: c.outlineOffset, color: c.outlineColor };
  });
  expect(s.style).toBe("solid");
  expect(s.width).toBe("2px");
  expect(s.offset).toBe("1px");
  expect(s.color).toBe(acc);
}

async function expectFocusStyle(page: Page) {
  await expectOutline(page, toggle(page));
}

test("Tab, Enter and Space reach and flip the toggle; focus style, chevron d, and folded links keep their names over clipped labels", async ({ page }) => {
  await board(page);
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  for (let i = 0; i < 5; i++) {
    await page.keyboard.press("Tab");
    if (await toggle(page).evaluate((el) => el === document.activeElement)) break;
  }
  const t = toggle(page);
  const chevron = t.locator("svg.icon path");
  await expect(t).toBeFocused();
  await expect(page.getByRole("button", { name: "折叠侧边栏", exact: true })).toBeFocused();
  await expectFocusStyle(page);
  await expect(chevron).toHaveAttribute("d", "M15 6l-6 6 6 6");
  await page.keyboard.press("Enter");
  await expect(frame(page)).toHaveClass(/folded/);
  await expect(page.getByRole("button", { name: "展开侧边栏", exact: true })).toBeFocused();
  await expect(t).toHaveAttribute("aria-expanded", "false");
  await expectFocusStyle(page);
  await expect(chevron).toHaveAttribute("d", "M9 6l6 6-6 6");
  await labelsClipped(page);
  for (const label of LABELS) await expect(nav(page).getByRole("link", { name: label, exact: true })).toBeVisible();
  await page.keyboard.press("Space");
  await expect(frame(page)).not.toHaveClass(/folded/);
  await expect(page.getByRole("button", { name: "折叠侧边栏", exact: true })).toBeFocused();
  await expect(t).toHaveAttribute("aria-expanded", "true");
  await expectFocusStyle(page);
  await expect(chevron).toHaveAttribute("d", "M15 6l-6 6 6 6");
});

test("a parent folds and unfolds by pointer, Enter and Space: focus style, caret, focus kept, children out of the role tree", async ({ page }) => {
  await board(page);
  const work = navParent(page, "工作");
  await expect(work).toHaveAttribute("aria-expanded", "true");
  await expect(work).toHaveAttribute("aria-controls", "menu-group-work");
  await expect(work.locator("svg.caret path")).toHaveAttribute("d", "M6 9l6 6 6-6");
  for (const label of PARENTS) await expect(navParent(page, label)).toBeVisible();
  for (const label of LABELS) await expect(nav(page).getByRole("link", { name: label, exact: true })).toBeVisible();

  await work.click();
  await expect(work).toBeFocused();
  await expect(work).toHaveAttribute("aria-expanded", "false");
  await expect(work.locator("svg.caret path")).toHaveAttribute("d", "M9 6l6 6-6 6");
  await expect(page.getByRole("link", { name: "待办清单", exact: true })).toHaveCount(0);
  for (const label of ["首页", "知识", "搜索", "成员", "燃尽图", "测试机"]) await expect(nav(page).getByRole("link", { name: label, exact: true })).toBeVisible();
  await work.click();
  await expect(work).toHaveAttribute("aria-expanded", "true");
  await expect(work.locator("svg.caret path")).toHaveAttribute("d", "M6 9l6 6 6-6");
  await expect(nav(page).getByRole("link", { name: "待办清单", exact: true })).toBeVisible();

  await toggle(page).focus();
  await page.keyboard.press("Tab");
  await expect(nav(page).getByRole("link", { name: "聊天", exact: true })).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(work).toBeFocused();
  await expectOutline(page, work);
  await page.keyboard.press("Enter");
  await expect(work).toHaveAttribute("aria-expanded", "false");
  await expect(work).toBeFocused();
  await expect(work.locator("svg.caret path")).toHaveAttribute("d", "M9 6l6 6-6 6");
  await page.keyboard.press("Space");
  await expect(work).toHaveAttribute("aria-expanded", "true");
  await expect(work).toBeFocused();
  await expect(work.locator("svg.caret path")).toHaveAttribute("d", "M6 9l6 6 6-6");
  await expect(page.getByRole("link", { name: "待办清单", exact: true })).toBeVisible();

  await toggle(page).focus();
  const order: string[] = [];
  for (let i = 0; i < 14; i++) {
    await page.keyboard.press("Tab");
    const at = await page.evaluate(() => {
      const el = document.activeElement as HTMLElement;
      return `${el.tagName === "BUTTON" ? "button" : "link"}:${el.getAttribute("aria-label") ?? el.textContent ?? ""}`;
    });
    order.push(at);
  }
  expect(order).toEqual(["link:聊天", "button:工作", "link:待办清单", "link:Sprint 看板", "link:时间线", "link:工作流", "button:知识", "link:首页", "link:知识", "link:代码", "link:搜索", "button:团队", "link:成员", "button:报表"]);
});

test("icons mode: parents remain toggle buttons, child icons come and go with their parent", async ({ page }) => {
  await board(page);
  await toggle(page).click();
  await expect(frame(page)).toHaveClass(/folded/);
  expect((await aside(page).boundingBox())?.width).toBe(56);
  const visibleIcons = () => nav(page).locator("svg.icon:visible").count();
  expect(await visibleIcons()).toBe(26);
  const carets = nav(page).locator("svg.caret");
  await expect(carets).toHaveCount(4);
  for (const caret of await carets.all()) await expect(caret).toBeVisible();
  for (const label of PARENTS) {
    const p = navParent(page, label);
    await expect(p).toBeVisible();
    await expect(p.locator("svg.icon")).toBeVisible();
    await expect(p.locator("svg.caret")).toBeVisible();
    const box = await p.locator(".label").boundingBox();
    expect(box).not.toBeNull();
    expect(box!.width).toBe(1);
    expect(box!.height).toBe(1);
  }
  const work = navParent(page, "工作");
  await expect(work).toHaveAttribute("aria-controls", "menu-group-work");
  await expect(work).toHaveAttribute("aria-expanded", "true");
  await work.click();
  await expect(work).toHaveAttribute("aria-expanded", "false");
  expect(await visibleIcons()).toBe(22);
  await expect(work.locator("svg.caret path")).toHaveAttribute("d", "M9 6l6 6-6 6");
  await work.click();
  await expect(work).toHaveAttribute("aria-expanded", "true");
  expect(await visibleIcons()).toBe(26);
  await expect(work.locator("svg.caret path")).toHaveAttribute("d", "M6 9l6 6 6-6");
});

test("at 900 px the folded menu is a compact bar above the page with no horizontal overflow", async ({ page }) => {
  await page.setViewportSize({ width: 900, height: 800 });
  await board(page);
  const cols = await frame(page).evaluate((el) => getComputedStyle(el).gridTemplateColumns);
  expect(cols.split(" ")).toHaveLength(1);
  const asideBox = await aside(page).boundingBox();
  const rightBox = await page.locator(".frame > .right").boundingBox();
  expect(asideBox!.width).toBeCloseTo(900, 0);
  expect(rightBox!.y).toBeGreaterThanOrEqual(asideBox!.y + asideBox!.height - 1);
  const mark = page.locator(".frame > aside .brand i");
  const openMark = await mark.boundingBox();
  expect(openMark?.width).toBe(26);
  expect(openMark?.height).toBe(26);
  await expect(mark).toHaveCSS("font-style", "normal");
  const b = page.getByRole("link", { name: "Cobaltite", exact: true });
  await expect(b).toHaveAttribute("href", "/home");
  await expect(page.getByRole("button", { name: "折叠侧边栏", exact: true })).toBeVisible();
  const openBrand = await brandLink(page).boundingBox();
  const openToggle = await toggle(page).boundingBox();
  expect(openToggle!.x).toBeGreaterThan(openBrand!.x + openBrand!.width - 1);
  expect(Math.abs(openToggle!.y + openToggle!.height / 2 - (openBrand!.y + openBrand!.height / 2))).toBeLessThanOrEqual(2);
  await labelsShown(page);
  await expect(navParent(page, "工作")).toHaveAttribute("aria-expanded", "true");
  for (const label of LABELS.slice(1, 5)) await expect(nav(page).getByRole("link", { name: label, exact: true })).toBeVisible();
  await expect(nav(page).getByRole("link", { name: "待办清单", exact: true })).toHaveCSS("padding-left", "36px");
  await toggle(page).click();
  await expect(frame(page)).toHaveClass(/folded/);
  await expect(page.getByRole("button", { name: "展开侧边栏", exact: true })).toBeVisible();
  const foldedMark = await mark.boundingBox();
  expect(foldedMark?.width).toBe(26);
  expect(foldedMark?.height).toBe(26);
  await expect(mark).toBeVisible();
  await expect(page.getByRole("link", { name: "Cobaltite", exact: true })).toBeVisible();
  const word = await page.locator(".frame > aside .brand .label").boundingBox();
  expect(word).not.toBeNull();
  expect(word!.width).toBe(1);
  expect(word!.height).toBe(1);
  const foldedToggle = await toggle(page).boundingBox();
  expect(foldedToggle!.x).toBeGreaterThan(foldedMark!.x + foldedMark!.width);
  expect(Math.abs(foldedToggle!.y + foldedToggle!.height / 2 - (foldedMark!.y + foldedMark!.height / 2))).toBeLessThanOrEqual(2);
  await expect(nav(page)).toHaveCSS("display", "flex");
  await expect(nav(page)).toHaveCSS("flex-wrap", "wrap");
  await labelsClipped(page);
  const visibleIcons = () => nav(page).locator("svg.icon:visible").count();
  expect(await visibleIcons()).toBe(26);
  const navBox = (await nav(page).boundingBox())!;
  const parentBoxes = async () =>
    Promise.all(
      PARENTS.map(async (label) => {
        const p = navParent(page, label);
        await expect(p).toBeVisible();
        await expect(p.locator("svg.icon")).toBeVisible();
        await expect(p.locator("svg.caret")).toBeVisible();
        const box = (await p.boundingBox())!;
        expect(box.y).toBeGreaterThanOrEqual(navBox.y - 1);
        expect(box.y + box.height).toBeLessThanOrEqual(navBox.y + navBox.height + 1);
        return box;
      }),
    );
  let boxes = await parentBoxes();
  for (const box of boxes) {
    expect(Math.abs(box.y - boxes[0]!.y)).toBeLessThanOrEqual(1);
    expect(box.width).toBeLessThan(navBox.width / 3);
  }
  // The folded bar is one compact line: the nav is no taller than a parent button, and an open
  // group's child icons flow in that line right after their parent (display: contents).
  expect(Math.abs(navBox.height - boxes[0]!.height)).toBeLessThanOrEqual(2);
  const openChild = (await nav(page).getByRole("link", { name: "待办清单", exact: true }).boundingBox())!;
  expect(Math.abs(openChild.y - boxes[0]!.y)).toBeLessThanOrEqual(2);
  expect(openChild.x).toBeGreaterThanOrEqual(boxes[0]!.x + boxes[0]!.width);
  const caretBox = await navParent(page, "工作").locator("svg.caret").boundingBox();
  expect(caretBox!.width).toBe(9);
  expect(caretBox!.height).toBe(9);

  const work = navParent(page, "工作");
  await work.click();
  await expect(work).toHaveAttribute("aria-expanded", "false");
  expect(await visibleIcons()).toBe(22);
  await expect(page.getByRole("link", { name: "待办清单", exact: true })).toHaveCount(0);
  await expect(page.getByRole("link", { name: "Sprint 看板", exact: true })).toHaveCount(0);
  await expect(page.getByRole("link", { name: "时间线", exact: true })).toHaveCount(0);
  await expect(page.getByRole("link", { name: "工作流", exact: true })).toHaveCount(0);
  boxes = await parentBoxes();
  for (const box of boxes) expect(Math.abs(box.y - boxes[0]!.y)).toBeLessThanOrEqual(1);
  const closedNavBox = (await nav(page).boundingBox())!;
  expect(Math.abs(closedNavBox.height - boxes[0]!.height)).toBeLessThanOrEqual(2);
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(overflow).toBeLessThanOrEqual(0);

  await page.reload();
  await expect(page.getByRole("region", { name: "T0001" })).toBeVisible();
  await expect(frame(page)).toHaveClass(/folded/);
  await expect(navParent(page, "工作")).toHaveAttribute("aria-expanded", "false");
  expect(await visibleIcons()).toBe(22);

  await toggle(page).click();
  await expect(frame(page)).not.toHaveClass(/folded/);
  await expect(navParent(page, "工作")).toHaveAttribute("aria-expanded", "false");
  expect(await nav(page).locator("a:visible").count()).toBe(18);
  await expect(page.getByRole("link", { name: "待办清单", exact: true })).toHaveCount(0);
  for (const label of ["知识", "首页", "搜索", "成员", "燃尽图", "测试机"]) await expect(page.getByRole("link", { name: label, exact: true })).toBeVisible();
});

test("a tab opened before the fold keeps its state until it loads again", async ({ page, context }) => {
  await board(page);
  const other = await context.newPage();
  await board(other);
  await toggle(page).click();
  await expect(frame(page)).toHaveClass(/folded/);
  expect((await aside(page).boundingBox())?.width).toBe(56);
  await expect(frame(other)).not.toHaveClass(/folded/);
  expect((await aside(other).boundingBox())?.width).toBe(190);
  await other.reload();
  await expect(other.getByRole("region", { name: "T0001" })).toBeVisible();
  await expect(frame(other)).toHaveClass(/folded/);
  expect((await aside(other).boundingBox())?.width).toBe(56);
  await other.close();
});

test("the 报表 parent shows its label open and only its icon and caret folded; a click hides its report links", async ({ page }) => {
  await board(page);
  const p = navParent(page, "报表");
  await expect(p).toBeVisible();
  await expect(p).toHaveAttribute("aria-expanded", "true");
  await expect(p).toHaveAttribute("aria-controls", "menu-group-reports");
  await expect(p.locator("svg.icon")).toBeVisible();
  await expect(p.locator("svg.caret")).toBeVisible();
  const openLabel = await p.locator(".label").boundingBox();
  expect(openLabel!.width).toBeGreaterThan(1);
  await expect(p.locator(".label")).toBeVisible();
  for (const label of REPORTS) await expect(nav(page).getByRole("link", { name: label, exact: true })).toBeVisible();

  await p.click();
  await expect(p).toHaveAttribute("aria-expanded", "false");
  await expect(p.locator("svg.caret path")).toHaveAttribute("d", "M9 6l6 6-6 6");
  await expect(page.getByRole("link", { name: "燃尽图", exact: true })).toHaveCount(0);
  await expect(page.getByRole("link", { name: "测试机", exact: true })).toHaveCount(0);
  await p.click();
  await expect(p).toHaveAttribute("aria-expanded", "true");
  await expect(nav(page).getByRole("link", { name: "燃尽图", exact: true })).toBeVisible();

  await toggle(page).click();
  await expect(frame(page)).toHaveClass(/folded/);
  await expect(p.locator("svg.icon")).toBeVisible();
  await expect(p.locator("svg.caret")).toBeVisible();
  const caret = await p.locator("svg.caret").boundingBox();
  expect(caret!.width).toBe(9);
  expect(caret!.height).toBe(9);
  const foldedLabel = await p.locator(".label").boundingBox();
  expect(foldedLabel).not.toBeNull();
  expect(foldedLabel!.width).toBe(1);
  expect(foldedLabel!.height).toBe(1);
  expect(await p.locator(".label").evaluate((el) => getComputedStyle(el).display)).not.toBe("none");
  await p.click();
  await expect(p).toHaveAttribute("aria-expanded", "false");
  await expect(page.getByRole("link", { name: "燃尽图", exact: true })).toHaveCount(0);
});

test("the closed groups survive reload, a new tab and stay while an open tab waits; apart from the sidebar fold", async ({ page, context }) => {
  await board(page);
  const other = await context.newPage();
  await board(other);
  await navParent(page, "工作").click();
  await expect(navParent(page, "工作")).toHaveAttribute("aria-expanded", "false");
  await expect(navParent(other, "工作")).toHaveAttribute("aria-expanded", "true");
  await expect(other.getByRole("link", { name: "待办清单", exact: true })).toBeVisible();

  await page.reload();
  await expect(page.getByRole("region", { name: "T0001" })).toBeVisible();
  await expect(navParent(page, "工作")).toHaveAttribute("aria-expanded", "false");
  await expect(page.getByRole("link", { name: "待办清单", exact: true })).toHaveCount(0);
  await other.reload();
  await expect(other.getByRole("region", { name: "T0001" })).toBeVisible();
  await expect(navParent(other, "工作")).toHaveAttribute("aria-expanded", "false");

  const third = await context.newPage();
  await board(third);
  await expect(navParent(third, "工作")).toHaveAttribute("aria-expanded", "false");
  await expect(third.getByRole("link", { name: "待办清单", exact: true })).toHaveCount(0);

  await toggle(page).click();
  await expect(frame(page)).toHaveClass(/folded/);
  await page.reload();
  await expect(page.getByRole("region", { name: "T0001" })).toBeVisible();
  await expect(frame(page)).toHaveClass(/folded/);
  await expect(navParent(page, "工作")).toHaveAttribute("aria-expanded", "false");
  await expect(page.getByRole("link", { name: "待办清单", exact: true })).toHaveCount(0);
  await other.close();
  await third.close();
});

test("a closed parent with an active child stays closed and marked with the accent background", async ({ page }) => {
  await page.goto("/board");
  await page.evaluate(() => localStorage.setItem("pm.menu.groups", JSON.stringify(["work"])));
  await page.reload();
  await expect(page.getByRole("region", { name: "T0001" })).toBeVisible();
  const work = navParent(page, "工作");
  await expect(work).toHaveAttribute("aria-expanded", "false");
  await expect(work).toHaveClass(/\bon\b/);
  await expect(page.getByRole("link", { name: "Sprint 看板", exact: true })).toHaveCount(0);
  const styles = await work.evaluate((el) => {
    const c = getComputedStyle(el);
    return { color: c.color, weight: c.fontWeight, background: c.backgroundColor };
  });
  expect(styles.color).toBe(await cssVar(page, "--acc"));
  expect(styles.weight).toBe("600");
  expect(styles.background).toBe(await cssVar(page, "--accbg"));
  await expect(navParent(page, "知识")).not.toHaveClass(/\bon\b/);
});

test("the brand link and header row stand open, folded and open again, and the brand goes home in both states", async ({ page }) => {
  await board(page);
  const mark = page.locator(".frame > aside .brand i");
  const word = page.locator(".frame > aside .brand .label");
  const b = page.getByRole("link", { name: "Cobaltite", exact: true });
  const t = toggle(page);
  const openMark = await mark.boundingBox();
  expect(openMark?.width).toBe(26);
  expect(openMark?.height).toBe(26);
  await expect(mark).toHaveCSS("font-style", "normal");
  const openWord = await word.boundingBox();
  expect(openWord!.width).toBeGreaterThan(1);
  await expect(word).toBeVisible();
  await expect(b).toHaveAttribute("href", "/home");
  const openBrand = await brandLink(page).boundingBox();
  const openToggle = await t.boundingBox();
  expect(openBrand!.x + openBrand!.width).toBeLessThanOrEqual(openToggle!.x + 1);
  expect(Math.abs(openBrand!.y + openBrand!.height / 2 - (openToggle!.y + openToggle!.height / 2))).toBeLessThanOrEqual(2);
  await b.click();
  await expect(page).toHaveURL(/\/home$/);
  await expect(page.getByRole("heading", { name: "首页" })).toBeVisible();
  await nav(page).getByRole("link", { name: "Sprint 看板", exact: true }).click();
  await expect(page).toHaveURL(/\/board$/);
  await expect(page.getByRole("region", { name: "T0001" })).toBeVisible();
  await t.click();
  await expect(frame(page)).toHaveClass(/folded/);
  const foldedMark = await mark.boundingBox();
  expect(foldedMark?.width).toBe(26);
  expect(foldedMark?.height).toBe(26);
  await expect(mark).toBeVisible();
  const foldedWord = await word.boundingBox();
  expect(foldedWord).not.toBeNull();
  expect(foldedWord!.width).toBe(1);
  expect(foldedWord!.height).toBe(1);
  await expect(page.getByRole("link", { name: "Cobaltite", exact: true })).toBeVisible();
  const foldedToggle = await t.boundingBox();
  expect(foldedToggle!.y).toBeGreaterThanOrEqual(foldedMark!.y + foldedMark!.height - 0.5);
  expect(Math.abs(foldedToggle!.x + foldedToggle!.width / 2 - (foldedMark!.x + foldedMark!.width / 2))).toBeLessThanOrEqual(2);
  await b.click();
  await expect(page).toHaveURL(/\/home$/);
  await expect(page.getByRole("heading", { name: "首页" })).toBeVisible();
  await nav(page).getByRole("link", { name: "Sprint 看板", exact: true }).click();
  await expect(page).toHaveURL(/\/board$/);
  await expect(frame(page)).toHaveClass(/folded/);
  await t.click();
  await expect(frame(page)).not.toHaveClass(/folded/);
  const againMark = await mark.boundingBox();
  expect(againMark?.width).toBe(26);
  expect(againMark?.height).toBe(26);
  const againWord = await word.boundingBox();
  expect(againWord!.width).toBeGreaterThan(1);
  const againBrand = await brandLink(page).boundingBox();
  const againToggle = await toggle(page).boundingBox();
  expect(againBrand!.x + againBrand!.width).toBeLessThanOrEqual(againToggle!.x + 1);
  expect(Math.abs(againBrand!.y + againBrand!.height / 2 - (againToggle!.y + againToggle!.height / 2))).toBeLessThanOrEqual(2);
});

test("other views keep their own aside and tree nav unchanged when the frame menu folds", async ({ page }) => {
  await page.route("**/api/spaces", (route) =>
    route.fulfill({
      contentType: "application/json",
      body: JSON.stringify({ spaces: [{ id: "main", label: "主要", children: [{ label: "页面一", path: "a/b" }] }], recent: [], main: "a/b" }),
    }),
  );
  const asideStyles = () =>
    page.locator("main aside").evaluate((el) => {
      const s = getComputedStyle(el);
      return [s.paddingLeft, s.paddingRight, s.overflowY];
    });
  const treeStyles = () =>
    page.locator("nav.tree a", { hasText: "页面一" }).evaluate((el) => {
      const s = getComputedStyle(el);
      return [s.paddingLeft, s.display];
    });
  await board(page);
  await navParent(page, "工作").click();
  await expect(navParent(page, "工作")).toHaveAttribute("aria-expanded", "false");
  await toggle(page).click();
  await expect(frame(page)).toHaveClass(/folded/);
  await page.goto("/issue/T0001");
  await expect(page.locator("main aside")).toBeVisible();
  expect(await asideStyles()).toEqual(["0px", "0px", "visible"]);
  await toggle(page).click();
  await expect(frame(page)).not.toHaveClass(/folded/);
  expect(await asideStyles()).toEqual(["0px", "0px", "visible"]);
  await page.goto("/pages");
  await expect(page.locator("nav.tree a", { hasText: "页面一" })).toBeVisible();
  expect(await treeStyles()).toEqual(["7px", "block"]);
  await toggle(page).click();
  await expect(frame(page)).toHaveClass(/folded/);
  expect(await treeStyles()).toEqual(["7px", "block"]);
});
