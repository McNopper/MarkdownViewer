// The page's entry script (design's mounting rule): it imports the bridge —
// which imports `present` — and starts it once. That import chain is the
// only thing that loads render-surface, so D5's edge stays literally the
// `present` entry and no second export exists on the surface module.
//
// Everything the shell may receive survives a late subscription (design
// C3's presentation gate): starting before or after the first payload is
// emitted is safe — `listen` catches it live, the pending payload flushes
// at page load, and a flush that still lands before the subscription is
// repaired by the bridge's post-subscription startup request, which makes
// the shell re-derive the presentation from state (W2 step 9).

import { start } from "./bridge/bridge";

start();
