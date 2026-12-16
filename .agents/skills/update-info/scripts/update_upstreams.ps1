param(
    [string]$UpstreamsDir = "d:\Projekty\Project Scarlett\upstreams",
    [int]$FallbackCount = 5,
    [switch]$ShowRecent,
    [switch]$NoPull
)

$ErrorActionPreference = "Continue"

if (-not (Test-Path -LiteralPath $UpstreamsDir)) {
    Write-Host "[ERROR] Upstreams directory not found: $UpstreamsDir" -ForegroundColor Red
    exit 1
}

$repos = Get-ChildItem -LiteralPath $UpstreamsDir -Directory | Where-Object {
    Test-Path -LiteralPath (Join-Path $_.FullName ".git")
} | Sort-Object Name

if (-not $repos -or $repos.Count -eq 0) {
    Write-Host "[WARN] No git repositories found in $UpstreamsDir" -ForegroundColor Yellow
    exit 0
}

$summary = @()

foreach ($repo in $repos) {
    $name = $repo.Name
    $path = $repo.FullName

    Write-Host "================================================================================" -ForegroundColor DarkCyan
    Write-Host "REPO: $name" -ForegroundColor Cyan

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
            Status     = "ERROR (no HEAD)"
            NewCommits = 0
            LatestDate = "-"
        }
        continue
    }
    $shortOld = (git -C $path rev-parse --short HEAD 2>$null)

    $fetchOutput = git -C $path fetch --all --prune 2>&1
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[ERROR] git fetch failed for ${name}:" -ForegroundColor Red
        $fetchOutput | ForEach-Object { Write-Host "  $_" -ForegroundColor Red }
        $latestDate = (git -C $path log -1 --format="%ad" --date=short $oldHead 2>$null)
        $summary += [PSCustomObject]@{
            Repo       = $name
            Status     = "FETCH ERROR"
            NewCommits = 0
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
            Status     = "ERROR (no upstream ref)"
            NewCommits = 0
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

        $summary += [PSCustomObject]@{
            Repo       = $name
            Status     = $statusText
            NewCommits = $newCount
            LatestDate = $latestDate
        }
    } else {
        Write-Host "[UP TO DATE] HEAD at $shortOld ($latestDate - $latestSubject)" -ForegroundColor Gray
        if ($ShowRecent) {
            Write-Host ""
            Write-Host "--- Recent $FallbackCount Commits ---" -ForegroundColor DarkGray
            git -C $path log -n $FallbackCount --format="%h | %ad | %an | %s" --date=short
        }

        $summary += [PSCustomObject]@{
            Repo       = $name
            Status     = "UP TO DATE"
            NewCommits = 0
            LatestDate = $latestDate
        }
    }
    Write-Host ""
}

# Check LMB GitHub Releases for newer source archive (since larp-more-better.git is binary-only)
$lmbSrcDir = Join-Path $UpstreamsDir "larp-more-better-src"
$lmbTagFile = Join-Path $lmbSrcDir ".release_tag"
if (Test-Path -LiteralPath $lmbSrcDir) {
    Write-Host "================================================================================" -ForegroundColor DarkCyan
    Write-Host "RELEASE SOURCE: larp-more-better-src (GitHub Releases)" -ForegroundColor Cyan
    $localTag = "(unknown)"
    if (Test-Path -LiteralPath $lmbTagFile) {
        $localTag = (Get-Content -LiteralPath $lmbTagFile -Raw).Trim()
    }
    try {
        $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/larp-more-better/larp-more-better/releases/latest" -Headers @{ "User-Agent" = "ProjectScarlett-UpdateInfo" } -TimeoutSec 15
        $remoteTag = $rel.tag_name
        $latestDate = if ($rel.published_at) { $rel.published_at.Substring(0, 10) } else { "-" }
        $srcAsset = $rel.assets | Where-Object { $_.name -like "*source*.zip" } | Select-Object -First 1
        if ($remoteTag -ne $localTag) {
            Write-Host "[NEW RELEASE: $localTag -> $remoteTag] ($latestDate)" -ForegroundColor Green
            if ($srcAsset) {
                Write-Host "Source ZIP: $($srcAsset.browser_download_url)" -ForegroundColor Yellow
            }
            $summary += [PSCustomObject]@{
                Repo       = "larp-more-better-src"
                Status     = "NEW RELEASE ($remoteTag)"
                NewCommits = 1
                LatestDate = $latestDate
            }
        } else {
            Write-Host "[UP TO DATE] Source archive at $localTag ($latestDate)" -ForegroundColor Gray
            $summary += [PSCustomObject]@{
                Repo       = "larp-more-better-src"
                Status     = "UP TO DATE ($localTag)"
                NewCommits = 0
                LatestDate = $latestDate
            }
        }
    } catch {
        Write-Host "[WARN] Could not query LMB GitHub Releases: $($_.Exception.Message)" -ForegroundColor Yellow
        $summary += [PSCustomObject]@{
            Repo       = "larp-more-better-src"
            Status     = "API WARN ($localTag)"
            NewCommits = 0
            LatestDate = "-"
        }
    }
    Write-Host ""
}

Write-Host "================================================================================" -ForegroundColor DarkCyan
Write-Host "SUMMARY" -ForegroundColor Cyan
$summary | Format-Table -AutoSize | Out-String | Write-Host
