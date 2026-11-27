// The page's entry script (design's mounting rule): it imports the bridge —
// which imports `present` — and starts it once. That import chain is the
// only thing that loads render-surface, so D5's edge stays literally the
// `present` entry and no second export exists on the surface module.
//
// Everything the shell may receive is buffered by its presentation gate
// (design C3): starting before or after the first payload is emitted is
// safe — `listen` either catches it live or the pending payload flushes at
// page load.

import { start } from "./bridge/bridge";

start();
