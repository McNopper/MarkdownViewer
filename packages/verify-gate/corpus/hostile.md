# Hostile HTML (the escaping oracle)

Script tag: <script>window.__pwned = true;</script>

Image with handler: <img src="x" onerror="window.__pwned = true">

Iframe: <iframe src="https://example.com"></iframe>

JS link: [click me](javascript:window.__pwned=true)

Data link: [data](data:text/html,<script>alert(1)</script>)

Normal text stays normal.
