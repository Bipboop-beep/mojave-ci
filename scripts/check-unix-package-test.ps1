<#
Tests scripts/check-unix-package.ps1 on made-up packages (no game file, no real package): a package that
passes gets its CHECKED.txt and is left byte for byte as it was; each refusal writes nothing.

  ./scripts/check-unix-package-test.ps1 -Checker <built package-check.exe> -Scratch <an empty scratch folder>

Runs where the check does: on Windows (Windows PowerShell 5.1 or PowerShell 7) and on Linux
(PowerShell 7: pwsh scripts/check-unix-package-test.ps1 -Checker <built package-check> -Scratch ...).
Needs git with origin fetched (a commit on origin's main and one that is not), and Windows' tar.exe
or, on Linux, bsdtar.
GitHub's command line is stood in for by a made-up gh whose answers each case chooses: nothing is
asked of GitHub. Prints PASS/FAIL a line and "fails: N"; status 0 only when nothing failed.
#>
param(
    [Parameter(Mandatory = $true)][string]$Checker,
    [Parameter(Mandatory = $true)][string]$Scratch
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$checkScript = Join-Path $PSScriptRoot 'check-unix-package.ps1'
# What differs between the systems: the name CHECKED.txt gives the system, tar, the PowerShell the
# check is run with (on Windows always Windows PowerShell 5.1, the older one), the checker's name.
# (Windows PowerShell 5.1 has no $IsWindows.)
$onWindows = $env:OS -eq 'Windows_NT'
if ($onWindows) {
    $system = 'Windows'
    $tar = Join-Path $env:SystemRoot 'System32\tar.exe'
    $shell = 'powershell'
    $checkerName = 'package-check.exe'
} else {
    $system = if ($IsMacOS) { 'macOS' } else { 'Linux' }
    $tar = 'bsdtar'
    $shell = Join-Path $PSHOME 'pwsh'
    $checkerName = 'package-check'
}
New-Item -ItemType Directory -Force -Path $Scratch | Out-Null
$Scratch = (Resolve-Path -LiteralPath $Scratch).Path
$script:fails = 0
function Check([string]$what, [bool]$ok) {
    if ($ok) { Write-Host "PASS $what" } else { Write-Host "FAIL $what"; $script:fails++ }
}
function Bytes([int]$seed, [int]$count) {
    $out = New-Object byte[] $count
    $x = [uint32]$seed
    for ($i = 0; $i -lt $count; $i++) {
        $x = [uint32](([uint64]$x * 1103515245 + 12345) % 4294967296)
        $out[$i] = [byte](($x -shr 16) -band 0xff)
    }
    return ,$out
}
function Sha([string]$path) { (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() }

$onMain = (& git -C $root rev-parse refs/remotes/origin/main).Trim()
# The repository the checked runs must be of: this checkout's origin.
$null = "$(& git -C $root remote get-url origin)" -match 'github\.com[:/]([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+?)(\.git)?/?$'
$repository = $Matches[1]
# A commit that is not on origin's main: a made-up one on no branch (a commit object of its own).
$tree = (& git -C $root rev-parse "$onMain^{tree}").Trim()
$offMain = ("not on main" | & git -C $root commit-tree $tree).Trim()
$game = Join-Path $Scratch 'FalloutNV.exe'
[System.IO.File]::WriteAllBytes($game, (Bytes 7 20000))
$testName = 'mojave-ci-preview-linux-x86_64-test'
$name = $testName
# A release package's name, and the crash service's file it must hold: a made-up one (public key only).
$releaseName = 'mojave-ci-preview-linux-x86_64'
$crashFile = Join-Path $Scratch 'crash-reports.txt'
$crashText = "# made up for the test`nhttps://0123abcd@o1.ingest.example.org/42`n"
[System.IO.File]::WriteAllText($crashFile, $crashText)
# The launcher: a program too, compared with the game as nv-viewer is.
$launcher = [byte[]](0x7f, 0x45, 0x4c, 0x46) + (Bytes 55 20000)
# The Linux package's program of the experimental script extender mode.
$extender = [byte[]](0x7f, 0x45, 0x4c, 0x46) + (Bytes 77 10000)
# The stand-in for gh: `gh auth status` ends with FAKE_GH_AUTH; anything else prints FAKE_GH_JSON's file.
$fakeGh = Join-Path $Scratch 'fake-gh.cmd'
[System.IO.File]::WriteAllText($fakeGh, "@echo off`r`nif `"%1`"==`"auth`" exit /b %FAKE_GH_AUTH%`r`ntype `"%FAKE_GH_JSON%`"`r`nexit /b 0`r`n")
if (-not $onWindows) {
    $fakeGh = Join-Path $Scratch 'fake-gh'
    [System.IO.File]::WriteAllText($fakeGh, "#!/bin/sh`nif [ `"`$1`" = auth ]; then exit `"`$FAKE_GH_AUTH`"; fi`ncat -- `"`$FAKE_GH_JSON`"`n")
    & chmod +x $fakeGh
}
# For a check run without -Checker: a stand-in for cargo that builds nothing, found first in PATH,
# and a target folder that holds the built checker under the name the script must look for.
$fakeCargo = Join-Path $Scratch 'fake-cargo'
$fakeTarget = Join-Path $Scratch 'fake-target'
$fakeRelease = Join-Path $fakeTarget 'release'
New-Item -ItemType Directory -Force -Path $fakeCargo, $fakeRelease | Out-Null
Copy-Item -LiteralPath $Checker -Destination (Join-Path $fakeRelease $checkerName)
if ($onWindows) {
    [System.IO.File]::WriteAllText((Join-Path $fakeCargo 'cargo.cmd'), "@exit /b 0`r`n")
} else {
    [System.IO.File]::WriteAllText((Join-Path $fakeCargo 'cargo'), "#!/bin/sh`nexit 0`n")
    & chmod +x (Join-Path $fakeCargo 'cargo')
}

# What each case changes; reset after every case.
function Defaults {
    $script:gh = $fakeGh
    $script:ghAuth = 0
    $script:answer = @{ headBranch = 'main'; event = 'workflow_dispatch'; workflowName = 'Preview packages (Linux, macOS)'; conclusion = 'success'; displayTitle = 'Preview packages test for linux-x86_64 (test) of x' }
    $script:extra = @()
    $script:readme = "MCI`n=====`n`nWhat this build can do today`n----------------------------`nThe program goes on to start the game.`nA second line of it.`n`nNot this paragraph.`n"
    $script:name = $testName
    # The package's crash-reports.txt ($null: none).
    $script:crash = $null
    $script:crashName = 'crash-reports.txt'
    # A Linux package's app/nv-viewer-se ($null: none), and its SHA256 in BUILD.txt ('': its own).
    $script:noExtender = $false
    $script:se = $extender
    $script:seSum = ''
    # A Windows ZIP instead of a .tar.gz.
    $script:windows = $false
    # The check run without -Checker, with the stand-in for cargo.
    $script:ownChecker = $false
}
Defaults
# The next case's package is the Windows ZIP of that name, built by the Windows workflow.
function Windows([string]$packageName) {
    $script:windows = $true
    $script:name = $packageName
    $script:answer.workflowName = 'Preview package (Windows)'
    $script:readme = "mojave-ci Windows preview`r`n`r`nWhat works`r`n----------`r`nThe whole game runs.`r`nA second line of it.`r`n`r`nNot this paragraph.`r`n"
}
$macTestName = 'mojave-ci-preview-macos-arm64-test'
$winTestName = 'mojave-ci-preview-2026-12-18.1-windows-x64-test'
$winReleaseName = 'mojave-ci-preview-2026-12-18.1-windows-x64'

# A made-up package: CASE's folder with play.sh, mojave-ci, app/nv-viewer (PROGRAM's bytes), for
# Linux app/nv-viewer-se ($se's bytes), BUILD.txt and
# $crash's crash-reports.txt (for Windows: Play.exe and app\FalloutNV.exe, no play.sh), named $name,
# archived (with $extra's entries too) as a .tar.gz (for Windows a .zip) with its .sha256; then
# check-unix-package.ps1 on it, the stand-in gh answering $answer (headSha: the commit unless the case
# sets it). Returns the script's status.
function Package([string]$case, [byte[]]$program, [string]$commit, [string]$built, [string]$programSum, [bool]$badSum) {
    $name = $script:name
    $dir = Join-Path $Scratch $case
    $package = Join-Path $dir $name
    New-Item -ItemType Directory -Force -Path (Join-Path $package 'app') | Out-Null
    if (-not $script:windows) { [System.IO.File]::WriteAllText((Join-Path $package 'play.sh'), "#!/bin/sh`n") }
    if ($null -ne $script:readme) { [System.IO.File]::WriteAllText((Join-Path $package 'READ ME.txt'), $script:readme) }
    if ($null -ne $script:crash) { [System.IO.File]::WriteAllText((Join-Path $package $script:crashName), $script:crash) }
    $exe = Join-Path $package $(if ($script:windows) { 'app\FalloutNV.exe' } else { 'app\nv-viewer' })
    [System.IO.File]::WriteAllBytes($exe, $program)
    if ($programSum -eq '') { $programSum = Sha $exe }
    $launcherFile = Join-Path $package $(if ($script:windows) { 'Play.exe' } else { 'mojave-ci' })
    [System.IO.File]::WriteAllBytes($launcherFile, $launcher)
    $seLines = @()
    if ($name -match 'linux-x86_64' -and $null -ne $script:se) {
        $seFile = Join-Path $package 'app/nv-viewer-se'
        [System.IO.File]::WriteAllBytes($seFile, $script:se)
        $seLines = @("app/nv-viewer-se SHA256: $(if ($script:seSum -eq '') { Sha $seFile } else { $script:seSum })")
    }
    if ($null -eq $script:se -and $script:seSum) {
        $seLines += "app/nv-viewer-se SHA256: $script:seSum"
    }
    if ($script:noExtender) { $seLines += "This package has no script extender mode." }
    if ($script:windows) {
        # As package-playtest.ps1 writes it: CRLF, the SHA256s in upper case, the Play.exe line.
        $build = @("mojave-ci Windows preview 2026-12-18.1", "Source commit: $commit", "app\FalloutNV.exe SHA256: $($programSum.ToUpperInvariant())",
            "Play.exe SHA256: $((Sha $launcherFile).ToUpperInvariant())", "Platform: Windows x64, Cargo profile release", $built,
            "Source: https://github.com/$repository/tree/$commit")
        [System.IO.File]::WriteAllText((Join-Path $package 'BUILD.txt'), (($build -join "`r`n") + "`r`n"))
        $archive = Join-Path $dir "$name.zip"
        $ErrorActionPreference = 'Continue'
        & $tar -a -cf $archive -C $dir $name $script:extra 2>$null
        $ErrorActionPreference = 'Stop'
    } else {
        $build = @("mojave-ci linux-x86_64 preview test", "Source commit: $commit", "app/nv-viewer SHA256: $programSum") + $seLines + @(
            "mojave-ci SHA256: $(Sha $launcherFile)",
            "Platform: linux-x86_64 (x86_64-unknown-linux-gnu), Cargo profile release", $built,
            "Source: https://github.com/$repository/tree/$commit")
        [System.IO.File]::WriteAllText((Join-Path $package 'BUILD.txt'), (($build -join "`n") + "`n"))
        $archive = Join-Path $dir "$name.tar.gz"
        $ErrorActionPreference = 'Continue'
        & $tar -czf $archive -C $dir $name $script:extra 2>$null
        $ErrorActionPreference = 'Stop'
    }
    Remove-Item -LiteralPath $package -Recurse -Force
    $sum = Sha $archive
    if ($badSum) { $sum = '0' * 64 }
    [System.IO.File]::WriteAllText("$archive.sha256", "$sum  $(Split-Path -Leaf $archive)`n")
    $answer = $script:answer.Clone()
    if (-not $answer.ContainsKey('headSha')) { $answer.headSha = $commit }
    $json = Join-Path $dir 'gh.json'
    [System.IO.File]::WriteAllText($json, ($answer | ConvertTo-Json))
    $env:FAKE_GH_JSON = $json
    $env:FAKE_GH_AUTH = "$($script:ghAuth)"
    $script:before = Sha $archive
    $work = Join-Path $dir 'work'
    New-Item -ItemType Directory -Force -Path $work | Out-Null
    $script:log = Join-Path $dir 'check.log'
    $checkerArguments = @('-Checker', $Checker)
    $oldPath = $env:PATH
    $oldTarget = $env:CARGO_TARGET_DIR
    if ($script:ownChecker) {
        $checkerArguments = @()
        $env:PATH = $fakeCargo + [System.IO.Path]::PathSeparator + $env:PATH
        $env:CARGO_TARGET_DIR = $fakeTarget
    }
    $ErrorActionPreference = 'Continue'
    & $shell -NoProfile -ExecutionPolicy Bypass -File $checkScript -Archive $archive -Game $game @checkerArguments -WorkIn $work -Gh $script:gh -CrashReports $crashFile *> $script:log
    $status = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    $env:PATH = $oldPath
    $env:CARGO_TARGET_DIR = $oldTarget
    $script:checked = Join-Path $dir "$name.CHECKED.txt"
    $script:archive = $archive
    $script:work = $work
    Defaults
    $status
}
$elf = [byte[]](0x7f, 0x45, 0x4c, 0x46) + (Bytes 99 30000)
$github = "Built by GitHub Actions, run https://github.com/$repository/actions/runs/4242, from refs/heads/main; this exact build was not started before it was packed."

# P. A package that passes: CHECKED.txt written with the run, the commit and the check's lines; the
# archive unchanged; nothing left of the extraction.
$st = Package 'pass' $elf $onMain $github '' $false
Check "P passes" ($st -eq 0)
$text = if (Test-Path -LiteralPath $checked) { Get-Content -LiteralPath $checked -Raw } else { Get-Content -LiteralPath $log -Raw }
Check "P CHECKED.txt names the run" ($text.Contains("Built by GitHub Actions, run https://github.com/$repository/actions/runs/4242"))
Check "P CHECKED.txt says GitHub confirmed it" ($text.Contains('GitHub confirms: run 4242'))
Check "P CHECKED.txt names the commit" ($text.Contains("Source commit: $onMain"))
Check "P CHECKED.txt links the source in origin's repository" ($text.Contains("https://github.com/$repository/tree/$onMain)"))
Check "P CHECKED.txt names the system it was checked on" ($text -match "Checked on [0-9-]{10} by the project, on $system, with package-check --game --max-run 4096 against")
Check "P CHECKED.txt has the program's line" ($text -match 'nv-viewer: 30004 bytes, shares 0 runs .* longest 0')
Check "P CHECKED.txt has the script extender program's line" ($text -match 'nv-viewer-se: 10004 bytes, shares 0 runs .* longest 0')
Check "P CHECKED.txt has the launcher's line" ($text -match 'mojave-ci: 20004 bytes, shares 0 runs .* longest 0')
Check "P CHECKED.txt has the 0 hits line" ($text -match '6 files, 0 needles: 0 hits')
Check "P CHECKED.txt ends with the READ ME's paragraph" ($text.Contains("What this build can do today (from the package's READ ME):`nThe program goes on to start the game.`nA second line of it.") -and -not $text.Contains('Not this paragraph'))
Check "P archive unchanged" ((Sha $archive) -eq $before)
Check "P extraction removed" (@(Get-ChildItem -LiteralPath $work -Force).Count -eq 0)
if ($st -ne 0) { Write-Host $text }

# Without -Checker: the checker cargo built, by the name it has on this system.
$script:ownChecker = $true
$st = Package 'own-checker' $elf $onMain $github '' $false
Check "K passes with the checker built here" ($st -eq 0)
if ($st -ne 0) { Write-Host (Get-Content -LiteralPath $log -Raw) }

# Refusals: status 1, no CHECKED.txt, the extraction gone.
function Refused([string]$what, [int]$st, [string]$why) {
    $said = Get-Content -LiteralPath $log -Raw
    Check "$what refused" ($st -eq 1 -and -not (Test-Path -LiteralPath $checked) -and $said.Contains($why))
    if (-not ($st -eq 1 -and $said.Contains($why))) { Write-Host $said }
    Check "$what extraction removed" (@(Get-ChildItem -LiteralPath $work -Force).Count -eq 0)
}
Refused 'S a wrong .sha256' (Package 'sum' $elf $onMain $github '' $true) "SHA256 is"
Refused 'H a program BUILD.txt does not name' (Package 'prog' $elf $onMain $github ('1' * 64) $false) "app/nv-viewer's SHA256"
Refused 'M a commit not on main' (Package 'main' $elf $offMain $github '' $false) "is not on origin's main"
$script:readme = "MCI`n`nSomething else`n"
Refused 'W a READ ME without what the build can do' (Package 'readme' $elf $onMain $github '' $false) "no paragraph under 'What this build can do today'"
$script:readme = $null
Refused 'W2 no READ ME' (Package 'no-readme' $elf $onMain $github '' $false) "has no READ ME.txt"
$branch = $github.Replace('refs/heads/main', 'refs/heads/main-not')
Refused 'B a run from another branch (BUILD.txt)' (Package 'branch' $elf $onMain $branch '' $false) "not refs/heads/main"
$local = "Built by scripts/package-playtest.sh on the packager's own machine (Linux x86_64); this exact build was not started before it was packed."
Refused 'B2 built elsewhere than GitHub' (Package 'local' $elf $onMain $local '' $false) "built by a GitHub Actions run"
$elsewhere = $github.Replace("github.com/$repository/", 'github.com/someone/nv-rs/')
Refused 'R a run address in another repository' (Package 'repo' $elf $onMain $elsewhere '' $false) "is not a run of $repository"
# What GitHub says, not BUILD.txt: each fact of the run checked.
$script:answer.headBranch = 'feature'
Refused 'G1 GitHub says another branch' (Package 'gh-branch' $elf $onMain $github '' $false) "was on branch 'feature'"
$script:answer.headSha = $offMain
Refused 'G2 GitHub says another commit' (Package 'gh-sha' $elf $onMain $github '' $false) "built $offMain"
$script:answer.workflowName = 'CI'
Refused 'G3 GitHub says another workflow' (Package 'gh-workflow' $elf $onMain $github '' $false) "not the package workflow"
$script:answer.event = 'push'
Refused 'G4 GitHub says not started by hand' (Package 'gh-event' $elf $onMain $github '' $false) "not by hand"
$script:answer.conclusion = 'failure'
Refused 'G5 GitHub says the run failed' (Package 'gh-failed' $elf $onMain $github '' $false) "ended 'failure'"
$script:gh = Join-Path $Scratch 'no-such-gh.exe'
Refused 'G6 no gh' (Package 'gh-missing' $elf $onMain $github '' $false) "(gh) is not installed"
$script:ghAuth = 1
Refused 'G7 gh not signed in' (Package 'gh-auth' $elf $onMain $github '' $false) "not signed in"
# A release package (a name without -test) holds the crash service's file, as -CrashReports has it;
# a test build none.
$script:name = $releaseName
$script:crash = $crashText
$st = Package 'release' $elf $onMain $github '' $false
Check "P2 a release package passes" ($st -eq 0)
$text = if (Test-Path -LiteralPath $checked) { Get-Content -LiteralPath $checked -Raw } else { Get-Content -LiteralPath $log -Raw }
Check "P2 CHECKED.txt has the 0 hits line" ($text -match '7 files, 0 needles: 0 hits')
if ($st -ne 0) { Write-Host $text }
$script:name = $releaseName
Refused 'C1 a release package without crash-reports.txt' (Package 'release-no-crash' $elf $onMain $github '' $false) "has no crash-reports.txt"
$script:name = $releaseName
$script:crash = "https://other0123@o1.ingest.example.org/42`n"
Refused 'C2 a release package with another crash service' (Package 'release-other-crash' $elf $onMain $github '' $false) "package-check found something"
$script:crash = $crashText
Refused 'C3 a test build with crash-reports.txt' (Package 'test-crash' $elf $onMain $github '' $false) "test build holds crash-reports.txt"
$script:crash = $crashText
$script:crashName = 'Crash-Reports.txt'
Refused 'C4 a test build with it under another case' (Package 'test-crash-case' $elf $onMain $github '' $false) "test build holds crash-reports.txt"
# Another commit of main, packaged by a run of main's head (the workflow's input "commit"): GitHub's
# run name, made from the inputs, must name it, and the run's own commit must be on main too.
$parent = (& git -C $root rev-parse "$onMain^").Trim()
$otherBuilt = "Built by GitHub Actions, run https://github.com/$repository/actions/runs/4242, from refs/heads/main; the workflow at $onMain built the source commit below; this exact build was not started before it was packed."
$script:answer.headSha = $onMain
$script:answer.displayTitle = "Preview packages 2026-11-26.1 for linux-x86_64 (test) of $parent"
$st = Package 'other' $elf $parent $otherBuilt '' $false
Check "D another commit of main passes" ($st -eq 0)
$text = if (Test-Path -LiteralPath $checked) { Get-Content -LiteralPath $checked -Raw } else { Get-Content -LiteralPath $log -Raw }
Check "D CHECKED.txt names the workflow's commit and the run name" ($text.Contains("the workflow at $onMain, also on main") -and $text.Contains("of $parent'"))
Check "D CHECKED.txt names the packaged commit" ($text.Contains("Source commit: $parent"))
if ($st -ne 0) { Write-Host $text }
$script:answer.headSha = $onMain
$script:answer.displayTitle = "Preview packages 2026-11-26.1 for linux-x86_64 (test) of $onMain"
Refused 'D2 a run name naming another commit' (Package 'other-title' $elf $parent $otherBuilt '' $false) "does not name it"
$script:answer.headSha = $offMain
$script:answer.displayTitle = "Preview packages 2026-11-26.1 for linux-x86_64 (test) of $parent"
Refused "D3 the run's own commit not on main" (Package 'other-off' $elf $parent $otherBuilt '' $false) "the run's own commit $offMain is not on origin's main"
$script:answer.headSha = $onMain
$script:answer.displayTitle = "Preview packages 2026-11-26.1 for linux-x86_64 (release) of $parent"
Refused 'D4 a run name of the other kind' (Package 'other-kind' $elf $parent $otherBuilt '' $false) "does not say (test)"
# The archive's own list: a second name that differs only in case, and a link.
$dupDir = Join-Path $Scratch 'dup-src'
New-Item -ItemType Directory -Force -Path (Join-Path $dupDir $name) | Out-Null
[System.IO.File]::WriteAllText((Join-Path $dupDir "$name\PLAY.SH"), "not the same file`n")
$dupTar = Join-Path $Scratch 'dup.tar'
$ErrorActionPreference = 'Continue'
& $tar -cf $dupTar -C $dupDir "$name/PLAY.SH" 2>$null
$ErrorActionPreference = 'Stop'
$script:extra = @("@$dupTar")
Refused 'T1 a name twice when case is ignored' (Package 'tar-case' $elf $onMain $github '' $false) "twice when case is ignored"
$linkSpec = Join-Path $Scratch 'link.mtree'
[System.IO.File]::WriteAllText($linkSpec, "#mtree`n$name/link type=link link=/etc/passwd mode=0777`n")
$script:extra = @("@$linkSpec")
Refused 'T2 a link in the archive' (Package 'tar-link' $elf $onMain $github '' $false) "not a plain file or folder"
# A name Windows cannot hold as it is (`notes.`: a trailing dot), beside `notes`.
$dotDir = Join-Path $Scratch 'dot-src'
New-Item -ItemType Directory -Force -Path (Join-Path $dotDir $name) | Out-Null
[System.IO.File]::WriteAllText((Join-Path $dotDir "$name\notes"), "one`n")
$dotSpec = Join-Path $Scratch 'dot.mtree'
[System.IO.File]::WriteAllText($dotSpec, "#mtree`n$name/notes. type=file mode=0644 contents=$((Join-Path $dotDir "$name\notes").Replace('\', '/'))`n$name/notes type=file mode=0644 contents=$((Join-Path $dotDir "$name\notes").Replace('\', '/'))`n")
$script:extra = @("@$dotSpec")
Refused 'T3 a name with a trailing dot' (Package 'tar-dot' $elf $onMain $github '' $false) "a name Windows cannot hold as it is"
# The game's bytes in the program: package-check's run limit (4096) is passed.
$copied = [byte[]](0x7f, 0x45, 0x4c, 0x46) + (Bytes 99 1000) + ([System.IO.File]::ReadAllBytes($game)[100..5299]) + (Bytes 98 1000)
Refused 'L a long run of the game in the program' (Package 'run' $copied $onMain $github '' $false) "package-check found something"
# No game program (app/nv-viewer not an ELF file): it is not compared, and that is refused.
$text = [System.Text.Encoding]::ASCII.GetBytes("just text, no program`n")
Refused 'N no program to compare' (Package 'none' $text $onMain $github '' $false) "names no app/nv-viewer"
# The same for the Linux package's app/nv-viewer-se: there, named by BUILD.txt, a program, and
# without the game's data.
$script:se = $null
Refused 'E1 a Linux package without app/nv-viewer-se' (Package 'se-none' $elf $onMain $github '' $false) "the package has no app/nv-viewer-se"
$script:seSum = '1' * 64
Refused 'E2 an app/nv-viewer-se BUILD.txt does not name' (Package 'se-sum' $elf $onMain $github '' $false) "app/nv-viewer-se's SHA256"
$script:se = $text
Refused 'E3 an app/nv-viewer-se that is no program' (Package 'se-text' $elf $onMain $github '' $false) "names no app/nv-viewer-se"
$script:se = $copied
Refused 'E4 a long run of the game in app/nv-viewer-se' (Package 'se-run' $elf $onMain $github '' $false) "package-check found something"
$script:noExtender = $true
$script:se = $null
Check "E5 Linux without the mode as declared passes" ((Package 'se-off' $elf $onMain $github '' $false) -eq 0)
$script:noExtender = $true
Refused 'E6 a program despite the declaration' (Package 'se-extra' $elf $onMain $github '' $false) "the package holds app/nv-viewer-se"
$script:noExtender = $true
$script:se = $null
$script:seSum = '1' * 64
Refused 'E7 a hash despite the declaration' (Package 'se-stale' $elf $onMain $github '' $false) "BUILD.txt lists app/nv-viewer-se"
# A macOS package has no such program, and passes without it.
$script:name = $macTestName
$st = Package 'mac' $elf $onMain $github '' $false
Check "PM a macOS package passes" ($st -eq 0)
$text = if (Test-Path -LiteralPath $checked) { Get-Content -LiteralPath $checked -Raw } else { Get-Content -LiteralPath $log -Raw }
Check "PM CHECKED.txt has the 0 hits line" ($text -match '5 files, 0 needles: 0 hits')
Check "PM CHECKED.txt names no app/nv-viewer-se" (-not $text.Contains('nv-viewer-se'))
if ($st -ne 0) { Write-Host $text }

# The Windows ZIP from its own workflow: the same checks, its own programs, BUILD.txt and READ ME.
Windows $winTestName
$st = Package 'win' $elf $onMain $github '' $false
Check "PW a Windows ZIP passes" ($st -eq 0)
$text = if (Test-Path -LiteralPath $checked) { Get-Content -LiteralPath $checked -Raw } else { Get-Content -LiteralPath $log -Raw }
Check "PW CHECKED.txt names the system it was checked on" ($text.Contains(" by the project, on $system, with package-check"))
Check "PW CHECKED.txt names the Windows workflow" ($text.Contains('is the package workflow (Preview package (Windows))'))
Check "PW CHECKED.txt has the game program's line" ($text -match 'FalloutNV\.exe: 30004 bytes, shares 0 runs .* longest 0')
Check "PW CHECKED.txt has Play.exe's line" ($text -match 'Play\.exe: 20004 bytes, shares 0 runs .* longest 0')
Check "PW CHECKED.txt has the 0 hits line" ($text -match '4 files, 0 needles: 0 hits')
Check "PW CHECKED.txt ends with the READ ME's paragraph" ($text.Contains("What works (from the package's READ ME):`nThe whole game runs.`nA second line of it.") -and -not $text.Contains('Not this paragraph'))
Check "PW archive unchanged" ((Sha $archive) -eq $before)
Check "PW extraction removed" (@(Get-ChildItem -LiteralPath $work -Force).Count -eq 0)
if ($st -ne 0) { Write-Host $text }
Windows $winReleaseName
$script:crash = $crashText
$st = Package 'win-release' $elf $onMain $github '' $false
Check "PW2 a Windows release ZIP passes" ($st -eq 0)
$text = if (Test-Path -LiteralPath $checked) { Get-Content -LiteralPath $checked -Raw } else { Get-Content -LiteralPath $log -Raw }
Check "PW2 CHECKED.txt has the 0 hits line" ($text -match '5 files, 0 needles: 0 hits')
if ($st -ne 0) { Write-Host $text }
Windows $winReleaseName
Refused 'CW a Windows release ZIP without crash-reports.txt' (Package 'win-release-no-crash' $elf $onMain $github '' $false) "has no crash-reports.txt"
Windows $winTestName
Refused 'HW a game program BUILD.txt does not name' (Package 'win-prog' $elf $onMain $github ('1' * 64) $false) "app/FalloutNV.exe's SHA256"
Windows $winTestName
$script:answer.workflowName = 'Preview packages (Linux, macOS)'
Refused 'GW a ZIP from the Linux and macOS workflow' (Package 'win-workflow' $elf $onMain $github '' $false) "not the package workflow (Preview package (Windows))"
Windows $winTestName
$script:readme = "MCI`r`n`r`nWhat this build can do today`r`n----`r`nThe Unix heading.`r`n"
Refused 'WW a Windows READ ME without What works' (Package 'win-readme' $elf $onMain $github '' $false) "no paragraph under 'What works'"
Windows $winTestName
Refused 'LW a long run of the game in the game program' (Package 'win-run' $copied $onMain $github '' $false) "package-check found something"

Write-Host "fails: $script:fails"
if ($script:fails -eq 0) { exit 0 } else { exit 1 }
