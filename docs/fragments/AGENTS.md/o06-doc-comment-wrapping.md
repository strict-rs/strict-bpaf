## Doc-comment wrapping

Line width is judged by **rendered** text, not raw source: a `[display](target)` intra-doc link costs only `display` (the `(target)` is invisible once rendered), so source lines with long link targets are intentionally long — wrap so the *visible* width is ~95–100, and don't reflow to a raw 100-column count.
