# T-016 measurement harness (test-system, mine): stream the process-tree RSS
# sample lines for MEM-001 (NFR-MEM-001's pinned scope - system.md: the main
# process plus the webview child processes it owns).
#
# One line per sample:  "<utcEpochMs> <totalWorkingSetBytes> <pid>=<ws>[;pid=<ws>...]"
# The child map is rebuilt every second (Get-CimInstance); the fast path just
# re-reads WorkingSet64 for the cached id set, so the cadence stays near the
# requested interval.
#
# Usage: powershell -File tools/sample-process-tree.ps1 -RootProcessId <pid>
#        [-IntervalMs 100] [-RebuildMs 1000]
param(
    [Parameter(Mandatory = $true)][int]$RootProcessId,
    [int]$IntervalMs = 100,
    [int]$RebuildMs = 1000
)

function Get-DescendantIds([int]$root) {
    $all = Get-CimInstance Win32_Process -ErrorAction SilentlyContinue
    $map = @{}
    foreach ($row in $all) {
        # CAST: Win32_Process ids are UInt32 while $root/Queue[int] are Int32 -
        # hashtable ContainsKey would silently miss (observed on T-016 before
        # this cast: the BFS stopped at the root and children never counted).
        $parent = [int]$row.ParentProcessId
        $child = [int]$row.ProcessId
        if (-not $map.ContainsKey($parent)) { $map[$parent] = @() }
        $map[$parent] += $child
    }
    $queue = New-Object System.Collections.Generic.Queue[int]
    $queue.Enqueue($root)
    $ids = New-Object System.Collections.Generic.List[int]
    while ($queue.Count -gt 0) {
        $current = $queue.Dequeue()
        $ids.Add($current)
        if ($map.ContainsKey($current)) {
            foreach ($child in $map[$current]) { $queue.Enqueue($child) }
        }
    }
    return $ids.ToArray()
}

$ids = @(Get-DescendantIds $RootProcessId)
$lastRebuild = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()

while ($true) {
    $now = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
    if ($now - $lastRebuild -ge $RebuildMs) {
        $ids = @(Get-DescendantIds $RootProcessId)
        $lastRebuild = $now
    }

    $total = [int64]0
    $parts = New-Object System.Collections.Generic.List[string]
    foreach ($id in $ids) {
        $proc = Get-Process -Id $id -ErrorAction SilentlyContinue
        if ($null -ne $proc) {
            $ws = $proc.WorkingSet64
            $total += $ws
            $parts.Add("${id}=$ws")
        }
    }
    $stamp = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
    Write-Output "$stamp $total $($parts -join ';')"

    $rootAlive = $null -ne (Get-Process -Id $RootProcessId -ErrorAction SilentlyContinue)
    if (-not $rootAlive) { break }
    Start-Sleep -Milliseconds $IntervalMs
}
