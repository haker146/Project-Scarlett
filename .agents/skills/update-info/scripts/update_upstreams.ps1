param(
    [string]$UpstreamsDir = "d:\Projekty\Project Scarlett\upstreams",
    [int]$FallbackCount = 5,
    [switch]$ShowRecent,
    [switch]$NoPull
)

$ErrorActionPreference = "Continue"

$trackedRepos = @(
    [PSCustomObject]@{
        Name = "larp-more-better"
        Role = "BASE"
        Url  = "https://git.gtahub.st/larp-more-better/larp-more-better.git"
    },
    [PSCustomObject]@{
        Name = "vodka"
        Role = "REF"
        Url  = "https://github.com/skuza-oss/VODKA.git"
    }
)

if (-not (Test-Path -LiteralPath $UpstreamsDir)) {
    New-Item -ItemType Directory -Force -Path $UpstreamsDir | Out-Null
}

$summary = @()

foreach ($spec in $trackedRepos) {
    $name = $spec.Name
    $role = $spec.Role
    $path = Join-Path $UpstreamsDir $name

    Write-Host "================================================================================" -ForegroundColor DarkCyan
    Write-Host "REPO: $name [$role]" -ForegroundColor Cyan

    if (-not (Test-Path -LiteralPath (Join-Path $path ".git"))) {
        Write-Host "[MISSING] Repository not found at $path" -ForegroundColor Yellow
        Write-Host "Expected URL: $($spec.Url)" -ForegroundColor DarkGray
        $summary += [PSCustomObject]@{
            Repo       = $name
            Role       = $role
            Status     = "MISSING"
            NewCommits = 0
            TagsAhead  = 0
            LatestDate = "-"
        }
        continue
    }

    $remoteUrl = (git -C $path remote get-url origin 2>$null)
    if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace($remoteUrl)) {
        $remoteUrl = "(unknown)"
    }

    $branch = (git -C $path rev-parse --abbrev-ref HEAD 2>$null)
    if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace($branch)) {
        $branch = "(detached)"
    }

    Write-Host "URL:    $remoteUrl"
    Write-Host "Branch: $branch"

    $oldHead = (git -C $path rev-parse HEAD 2>$null)
    if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace($oldHead)) {
        Write-Host "[ERROR] Could not resolve HEAD for $name" -ForegroundColor Red
        $summary += [PSCustomObject]@{
            Repo       = $name
            Role       = $role
            Status     = "ERROR (no HEAD)"
            NewCommits = 0
            TagsAhead  = 0
            LatestDate = "-"
        }
        continue
    }
    $shortOld = (git -C $path rev-parse --short HEAD 2>$null)

    $fetchOutput = git -C $path fetch --all --tags --prune 2>&1
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[ERROR] git fetch failed for ${name}:" -ForegroundColor Red
        $fetchOutput | ForEach-Object { Write-Host "  $_" -ForegroundColor Red }
        $latestDate = (git -C $path log -1 --format="%ad" --date=short $oldHead 2>$null)
        $summary += [PSCustomObject]@{
            Repo       = $name
            Role       = $role
            Status     = "FETCH ERROR"
            NewCommits = 0
            TagsAhead  = 0
            LatestDate = $latestDate
        }
        continue
    }

    $upstreamRef = (git -C $path rev-parse --abbrev-ref --symbolic-full-name "@{u}" 2>$null)
    if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace($upstreamRef)) {
        $originHead = (git -C $path rev-parse --abbrev-ref origin/HEAD 2>$null)
        if ($LASTEXITCODE -eq 0 -and -not [string]::IsNullOrWhiteSpace($originHead) -and $originHead -ne "origin/HEAD") {
            $upstreamRef = $originHead
        } else {
            $upstreamRef = "origin/$branch"
        }
    }

    git -C $path rev-parse --verify $upstreamRef 2>$null | Out-Null
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[ERROR] Could not resolve upstream ref '$upstreamRef' for $name" -ForegroundColor Red
        $summary += [PSCustomObject]@{
            Repo       = $name
            Role       = $role
            Status     = "ERROR (no upstream ref)"
            NewCommits = 0
            TagsAhead  = 0
            LatestDate = "-"
        }
        continue
    }

    $shortNew = (git -C $path rev-parse --short $upstreamRef 2>$null)
    $newCountRaw = (git -C $path rev-list --count "$oldHead..$upstreamRef" 2>$null)
    $newCount = 0
    if ($newCountRaw -match '^\d+$') {
        $newCount = [int]$newCountRaw
    }

    $latestDate = (git -C $path log -1 --format="%ad" --date=short $upstreamRef 2>$null)
    $latestSubject = (git -C $path log -1 --format="%s" $upstreamRef 2>$null)
    $statusText = "UP TO DATE"

    if ($newCount -gt 0) {
        Write-Host "[NEW: $newCount commits] $shortOld -> $shortNew" -ForegroundColor Green
        Write-Host ""
        Write-Host "--- Commits ---" -ForegroundColor Yellow
        git -C $path log --format="%h | %ad | %an | %s" --date=short "$oldHead..$upstreamRef"
        Write-Host ""
        Write-Host "--- Diff Stat ---" -ForegroundColor Yellow
        git -C $path diff --stat "$oldHead..$upstreamRef"

        $statusText = "NEW ($newCount)"
        if (-not $NoPull) {
            $mergeOut = git -C $path merge --ff-only $upstreamRef 2>&1
            if ($LASTEXITCODE -ne 0) {
                Write-Host "[WARN] Fast-forward merge failed (local branch may have diverged). Local HEAD unchanged." -ForegroundColor Yellow
                $mergeOut | ForEach-Object { Write-Host "  $_" -ForegroundColor Yellow }
                $statusText = "NEW ($newCount, non-FF)"
            } else {
                Write-Host "[PULLED] Fast-forwarded $branch to $shortNew" -ForegroundColor Green
            }
        } else {
            $statusText = "NEW ($newCount, NoPull)"
        }
    } else {
        Write-Host "[UP TO DATE] HEAD at $shortOld ($latestDate - $latestSubject)" -ForegroundColor Gray
        if ($ShowRecent) {
            Write-Host ""
            Write-Host "--- Recent $FallbackCount Commits ---" -ForegroundColor DarkGray
            git -C $path log -n $FallbackCount --format="%h | %ad | %an | %s" --date=short
        }
    }

    # Check for release tags that are newer than $upstreamRef (e.g. v0.7.0-experimental on larp-more-better)
    # Ignore older orphaned-history tags whose commit date predates $upstreamRef.
    $aheadTags = @()
    $upstreamEpochRaw = (git -C $path log -1 --format="%ct" $upstreamRef 2>$null)
    $upstreamEpoch = 0L
    if ($upstreamEpochRaw -match '^\d+$') { $upstreamEpoch = [int64]$upstreamEpochRaw }

    $allTags = git -C $path tag -l --sort=-creatordate 2>$null
    foreach ($tag in $allTags) {
        if ([string]::IsNullOrWhiteSpace($tag)) { continue }
        $tagCommit = (git -C $path rev-parse "$tag^{commit}" 2>$null)
        if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace($tagCommit)) { continue }
        git -C $path merge-base --is-ancestor $tagCommit $upstreamRef 2>$null
        if ($LASTEXITCODE -ne 0) {
            git -C $path merge-base --is-ancestor $upstreamRef $tagCommit 2>$null
            $isDescendant = ($LASTEXITCODE -eq 0)
            $tEpochRaw = (git -C $path log -1 --format="%ct" $tagCommit 2>$null)
            $tEpoch = 0L
            if ($tEpochRaw -match '^\d+$') { $tEpoch = [int64]$tEpochRaw }

            if ($isDescendant -or $tEpoch -gt $upstreamEpoch) {
                $tShort = (git -C $path rev-parse --short $tagCommit 2>$null)
                $tDate = (git -C $path log -1 --format="%ad" --date=short $tagCommit 2>$null)
                $tSubj = (git -C $path log -1 --format="%s" $tagCommit 2>$null)
                $kind = if ($isDescendant) { "ahead" } else { "orphan-newer" }
                $aheadTags += [PSCustomObject]@{
                    Tag     = $tag
                    Kind    = $kind
                    Hash    = $tShort
                    Date    = $tDate
                    Subject = $tSubj
                }
            }
        }
    }

    if ($aheadTags.Count -gt 0) {
        Write-Host ""
        Write-Host "--- Tags Ahead of $upstreamRef ($($aheadTags.Count)) ---" -ForegroundColor Magenta
        foreach ($at in $aheadTags) {
            Write-Host "  $($at.Tag) [$($at.Kind)] | $($at.Hash) | $($at.Date) | $($at.Subject)" -ForegroundColor Magenta
        }
        $latestTagDate = $aheadTags[0].Date
        if ($latestTagDate -gt $latestDate) {
            $latestDate = $latestTagDate
        }
    }

    $summary += [PSCustomObject]@{
        Repo       = $name
        Role       = $role
        Status     = $statusText
        NewCommits = $newCount
        TagsAhead  = $aheadTags.Count
        LatestDate = $latestDate
    }
    Write-Host ""
}

Write-Host "================================================================================" -ForegroundColor DarkCyan
Write-Host "SUMMARY" -ForegroundColor Cyan
$summary | Format-Table -AutoSize | Out-String | Write-Host
