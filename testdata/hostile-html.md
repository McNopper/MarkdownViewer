# Hostile content fixture (P0: raw HTML is escaped, never executed)

Script tag: <script>window.__pwned = true;</script>

Image with handler: <img src="x" onerror="window.__pwned = true">

Iframe: <iframe src="https://example.com"></iframe>

Inline event: <div onclick="window.__pwned = true">click</div>

JS link: [click me](javascript:alert(1))

Data link: [data](data:text/html,<script>alert(1)</script>)

Normal text stays normal.
