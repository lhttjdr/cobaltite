import { cleanup, configure } from "@testing-library/react";
import { afterEach } from "vitest";

// The machine can be busy with builds: a second is too short then, and says nothing about the screen.
configure({ asyncUtilTimeout: 5000 });

Object.defineProperty(window, "matchMedia", { value: () => ({ matches: false, addEventListener() {}, removeEventListener() {} }) });
globalThis.ResizeObserver = class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
window.scrollTo = () => {};
afterEach(cleanup);
