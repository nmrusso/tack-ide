/** Test entry of the terminals feature (R6, R9): fakes, fixtures, and what other tests drive. */
export { mockTerminalsApi, resetTerminalsApiFake } from "./adapters/terminalsApi.fake";
export { createFakeXterm, FakeXterm, fakeXterms, mockXtermFactory } from "./adapters/xtermFactory.fake";
export { attachTerminal, resetTerminalPool } from "./ui/stores/terminalPool";
