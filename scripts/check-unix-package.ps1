<#
Checks a preview package that GitHub Actions built without the game, on a machine that has the game,
before it is published, and writes the text published beside it: a Linux or macOS .tar.gz
(.github/workflows/preview-packages.yml) or the Windows .zip (.github/workflows/preview-package-windows.yml).
The archive itself is never changed: it is published byte for byte as GitHub built it, so the Unix
permissions inside a .tar.gz (play.sh, mojave-ci and the programs in app executable) stay exactly as they were made on Linux or
macOS, and its .sha256 stays valid. (Re-packing on Windows would lose them: NTFS keeps no Unix modes.)

  ./scripts/check-unix-package.ps1 -Archive <downloaded>\mojave-ci-preview-linux-x86_64-test.tar.gz -Game '<game folder>\FalloutNV.exe'
  ./scripts/check-unix-package.ps1 -Archive <downloaded>\mojave-ci-preview-2026-12-18.1-windows-x64.zip -Game '<game folder>\FalloutNV.exe'

It runs on Windows (Windows PowerShell 5.1 or PowerShell 7) and on Linux (PowerShell 7, with bsdtar:
GNU tar cannot read a .zip). Either system checks every kind of package, and CHECKED.txt names the
system it ran on. On Linux:

  pwsh scripts/check-unix-package.ps1 -Archive <downloaded>/mojave-ci-preview-linux-x86_64-test.tar.gz -Game '<game folder>/FalloutNV.exe'

What it checks, each one a refusal (status 1, nothing written) when it fails:
1. The archive's SHA256 is the one in the .sha256 file beside it (as the workflow uploaded both).
2. The archive's own list (read before extracting): only plain files and folders (no links), every
   name under "<base>/", no "..", no two names equal when case is ignored.
3. It holds one package folder, <base>, with BUILD.txt and its programs (a .tar.gz: play.sh, mojave-ci
   and app/nv-viewer, for Linux also app/nv-viewer-se unless BUILD.txt says the mode is
   absent; a .zip: Play.exe and app/FalloutNV.exe); the programs' SHA256s are the ones
   BUILD.txt names; and READ ME.txt, whose first paragraph under "What this build can do today" (each
   Unix system's own words; the Windows READ ME's "What works") ends CHECKED.txt. A release package
   (a name without -test) holds crash-reports.txt, a test build none.
4. BUILD.txt names a run of this checkout's origin (a GitHub repository) from refs/heads/main, and
   GitHub itself (gh, signed in) says that run is the archive's package workflow, started by hand,
   on main, and that it succeeded, at BUILD.txt's commit or, for a run that packaged another commit
   of main (its input "commit"), at a commit of main with a run name ending "of <BUILD.txt's commit>"
   (the workflow's run-name names its input); and the commit is on origin's main (git fetch, then
   git merge-base --is-ancestor), so the published source link holds.
5. package-check --game <FalloutNV.exe> --max-run 4096 on the extracted folder ends with status 0,
   read as many files as the archive lists, and names every program of 3 with their longest runs shared with
   the game (no data of the game's program in it); for a release package also --crash-reports
   (its crash-reports.txt is the repository's, a public key only).
Then it writes <archive name without .tar.gz or .zip>.CHECKED.txt beside the archive: which run built it, from
which commit, the check's date and result lines. That file is published beside the archive and its
.sha256, and its text goes into the release notes.

-Checker: a built package-check.exe, on Linux package-check (default: built here with cargo, release
profile).
The game's file is only read; nothing of it is written anywhere.
#>
param(
    [Parameter(Mandatory = $true)][string]$Archive,
    [Parameter(Mandatory = $true)][string]$Game,
    [string]$Checker = '',
    # Where the archive is extracted for the check (a fresh folder inside it, removed after);
    # default the system's temporary folder.
    [string]$WorkIn = '',
    # GitHub's command line, signed in (gh auth login): asked what the run really was.
    [string]$Gh = 'gh',
    # The crash service's file a release package must hold (default: this checkout's
    # distribution/crash-reports.txt).
    [string]$CrashReports = ''
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
# (Windows PowerShell 5.1 has no $IsWindows.)
$onWindows = $env:OS -eq 'Windows_NT'
# The system CHECKED.txt says the check was made on.
$system = if ($onWindows) { 'Windows' } elseif ($IsMacOS) { 'macOS' } else { 'Linux' }

function Refuse([string]$why) {
    Write-Host "check-unix-package: REFUSED: $why"
    exit 1
}

if (-not (Test-Path -LiteralPath $Archive -PathType Leaf)) { Refuse "no archive at $Archive" }
if (-not (Test-Path -LiteralPath $Game -PathType Leaf)) { Refuse "no game file at $Game (the game's FalloutNV.exe)" }
$Archive = (Resolve-Path -LiteralPath $Archive).Path
$Game = (Resolve-Path -LiteralPath $Game).Path
$name = Split-Path -Leaf $Archive
# What each kind of package holds: its programs, each with the name BUILD.txt gives its SHA256; the
# workflow that builds it; the READ ME's heading whose first paragraph ends CHECKED.txt; tar's
# letter for gzip (bsdtar, which Windows' tar.exe is too, reads a .zip without one).
if ($name.EndsWith('.tar.gz')) {
    $extension = '.tar.gz'
    $programs = [ordered]@{ 'app/nv-viewer' = 'app/nv-viewer'; 'mojave-ci' = 'mojave-ci' }
    $required = @('play.sh', 'BUILD.txt')
    $workflow = 'Preview packages (Linux, macOS)'
    $canDoHeading = 'What this build can do today'
    $z = 'z'
} elseif ($name.EndsWith('.zip')) {
    $extension = '.zip'
    $programs = [ordered]@{ 'app/FalloutNV.exe' = 'app\FalloutNV.exe'; 'Play.exe' = 'Play.exe' }
    $required = @('BUILD.txt')
    $workflow = 'Preview package (Windows)'
    $canDoHeading = 'What works'
    $z = ''
} else { Refuse "$name is neither a .tar.gz nor a .zip" }
$base = $name.Substring(0, $name.Length - $extension.Length)
$folderOfArchive = Split-Path -Parent $Archive
$checked = Join-Path $folderOfArchive "$base.CHECKED.txt"
if (Test-Path -LiteralPath $checked) { Refuse "$checked already exists: move it away first" }

# 1. The archive as GitHub uploaded it.
$sumFile = "$Archive.sha256"
if (-not (Test-Path -LiteralPath $sumFile -PathType Leaf)) { Refuse "no $sumFile beside the archive" }
$sumLine = (Get-Content -LiteralPath $sumFile -TotalCount 1)
$expected = ($sumLine -split '\s+')[0].ToLowerInvariant()
$actual = (Get-FileHash -LiteralPath $Archive -Algorithm SHA256).Hash.ToLowerInvariant()
if ($expected -ne $actual) { Refuse "the archive's SHA256 is $actual, its .sha256 file says $expected" }

# 2. The archive's own list, before anything is extracted: only plain files and folders, every
#    name under "<base>/", no `..`, and no two names that differ only in case (Windows' folders
#    would hold only one of them, and the check would then not see what is published).
if ($onWindows) {
    $tar = Join-Path $env:SystemRoot 'System32\tar.exe'
    if (-not (Test-Path -LiteralPath $tar)) { $tar = 'tar' }
} else {
    # The same program as Windows' tar.exe, by its own name: `tar` is GNU tar on most Linux systems,
    # which reads no .zip and lists a .tar.gz in another form.
    $tar = 'bsdtar'
    if (-not (Get-Command $tar -ErrorAction SilentlyContinue)) { Refuse "bsdtar is not installed (the package libarchive-tools or libarchive): GNU tar cannot read a .zip" }
}
$ErrorActionPreference = 'Continue'
$names = @(& $tar "-t$($z)f" $Archive 2>$null | ForEach-Object { "$_" })
$namesStatus = $LASTEXITCODE
$long = @(& $tar "-tv$($z)f" $Archive 2>$null | ForEach-Object { "$_" })
$longStatus = $LASTEXITCODE
$ErrorActionPreference = 'Stop'
if ($namesStatus -ne 0 -or $longStatus -ne 0) { Refuse "tar could not list $name" }
if ($names.Count -eq 0 -or $names.Count -ne $long.Count) { Refuse "tar's two listings of $name do not agree" }
$seen = New-Object 'System.Collections.Generic.HashSet[string]'
$listedFiles = 0
for ($i = 0; $i -lt $names.Count; $i++) {
    $entry = $names[$i]
    $kind = $long[$i].Substring(0, 1)
    if ($kind -ne '-' -and $kind -ne 'd') { Refuse "the archive holds $entry, which is not a plain file or folder (a link or a device)" }
    if ($long[$i].Contains(' link to ')) { Refuse "the archive holds $entry as a hard link" }
    if ($entry -ne "$base/" -and -not $entry.StartsWith("$base/")) { Refuse "the archive holds $entry, outside $base/" }
    if (($entry -split '/') -contains '..') { Refuse "the archive holds $entry, with a .. in it" }
    # A name Windows cannot hold as it is (a trailing dot or space, a reserved character) would be
    # checked under another name, or not removed after.
    foreach ($part in ($entry.TrimEnd('/') -split '/')) {
        if ($part -match '[. ]$' -or $part -match '[\\:*?"<>|]') { Refuse "the archive holds $entry, a name Windows cannot hold as it is" }
    }
    if (-not $seen.Add($entry.TrimEnd('/').ToLowerInvariant())) { Refuse "the archive holds $entry twice when case is ignored" }
    if ($kind -eq '-') { $listedFiles++ }
}

# 3. Extracted into a fresh folder of its own (bsdtar and Windows' own tar read .tar.gz and .zip).
if ($WorkIn -eq '') { $WorkIn = [System.IO.Path]::GetTempPath() }
$work = Join-Path $WorkIn ("mojave-ci-check-" + [System.Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $work | Out-Null
try {
    & $tar "-x$($z)f" $Archive -C $work
    if ($LASTEXITCODE -ne 0) { Refuse "tar could not extract $name" }
    $tops = @(Get-ChildItem -LiteralPath $work -Force)
    if ($tops.Count -ne 1 -or -not $tops[0].PSIsContainer -or $tops[0].Name -ne $base) { Refuse "the archive must hold exactly one package folder, $base" }
    $package = $tops[0].FullName
    foreach ($file in $required) {
        if (-not (Test-Path -LiteralPath (Join-Path $package $file) -PathType Leaf)) { Refuse "the package has no $file" }
    }
    # A release package sends crash reports when the player agrees (the crash service's file beside
    # the launcher); a test build sends none.
    $release = -not $base.EndsWith('-test')
    $hasCrashFile = Test-Path -LiteralPath (Join-Path $package 'crash-reports.txt') -PathType Leaf
    if ($release -and -not $hasCrashFile) { Refuse "the release package has no crash-reports.txt" }
    # (The archive's own list, in lower case: Windows finds the file under any case, Linux only
    # as it is named.)
    if (-not $release -and $seen.Contains("$base/crash-reports.txt".ToLowerInvariant())) { Refuse "the test build holds crash-reports.txt (a test build sends no crash reports)" }
    if ($release) {
        if ($CrashReports -eq '') { $CrashReports = Join-Path $root 'distribution\crash-reports.txt' }
        if (-not (Test-Path -LiteralPath $CrashReports -PathType Leaf)) { Refuse "no crash service file at $CrashReports to compare the package's with" }
    }
    $build = Get-Content -LiteralPath (Join-Path $package 'BUILD.txt')
    if ($extension -eq '.tar.gz' -and $name -match 'linux-x86_64') {
        if ($build -ccontains 'This package has no script extender mode.') {
            if ($seen.Contains("$base/app/nv-viewer-se".ToLowerInvariant())) {
                Refuse "BUILD.txt says no script extender mode but the package holds app/nv-viewer-se"
            }
            if ($build -match '^app/nv-viewer-se SHA256:') {
                Refuse "BUILD.txt lists app/nv-viewer-se despite declaring no script extender mode"
            }
        } else {
            $programs.Insert(1, 'app/nv-viewer-se', 'app/nv-viewer-se')
        }
    }
    foreach ($file in $programs.Keys) {
        if (-not (Test-Path -LiteralPath (Join-Path $package $file) -PathType Leaf)) { Refuse "the package has no $file" }
    }
    $title = $build[0]
    $commit = ''
    $sums = @{}
    $run = ''
    $runUrl = ''
    $runRef = ''
    foreach ($line in $build) {
        if ($line -match '^Source commit: ([0-9a-f]{40})$') { $commit = $Matches[1] }
        # (The Windows package writes its SHA256s in upper case.)
        foreach ($program in $programs.Keys) {
            if ($line -match ('^' + [regex]::Escape($programs[$program]) + ' SHA256: ([0-9a-f]{64})$')) { $sums[$program] = $Matches[1].ToLowerInvariant() }
        }
        if ($line -match '^Built by GitHub Actions, run (\S+), from (\S+); ') { $run = $line; $runUrl = $Matches[1]; $runRef = $Matches[2] }
    }
    if ($commit -eq '') { Refuse "BUILD.txt names no source commit" }
    foreach ($program in $programs.Keys) {
        $actualSum = (Get-FileHash -LiteralPath (Join-Path $package $program) -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($sums[$program] -ne $actualSum) { Refuse "$program's SHA256 is $actualSum, BUILD.txt says '$($sums[$program])'" }
    }
    # What this build does, for CHECKED.txt's last paragraph: the first paragraph of the package's own
    # READ ME under its heading (each system's READ ME says it for that system, so the published
    # text cannot say something else).
    $readMe = Join-Path $package 'READ ME.txt'
    if (-not (Test-Path -LiteralPath $readMe -PathType Leaf)) { Refuse "the package has no READ ME.txt" }
    $readLines = @([System.IO.File]::ReadAllLines($readMe))
    $at = [Array]::IndexOf($readLines, $canDoHeading)
    $canDo = @()
    if ($at -ge 0) {
        $i = $at + 1
        if ($i -lt $readLines.Count -and $readLines[$i] -match '^-+$') { $i++ }
        while ($i -lt $readLines.Count -and $readLines[$i].Trim() -ne '') { $canDo += $readLines[$i]; $i++ }
    }
    if ($canDo.Count -eq 0) { Refuse "the package's READ ME.txt has no paragraph under '$canDoHeading'" }

    # 4. Built by the package workflow from main, as GitHub itself says (not only BUILD.txt), at a
    #    commit that is on origin's main.
    if ($run -eq '') { Refuse "BUILD.txt does not say it was built by a GitHub Actions run" }
    # The repository is this checkout's origin (the project's, or a fork's for its own packages):
    # the run, the commit and the published source link are all of it.
    $origin = (& git -C $root remote get-url origin)
    if ("$origin" -notmatch 'github\.com[:/]([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+?)(\.git)?/?$') { Refuse "this checkout's origin ($origin) is not a GitHub repository" }
    $repository = $Matches[1]
    if ($runUrl -notmatch ('^https://github\.com/' + [regex]::Escape($repository) + '/actions/runs/([0-9]+)$')) { Refuse "BUILD.txt's run $runUrl is not a run of $repository" }
    $runId = $Matches[1]
    if ($runRef -ne 'refs/heads/main') { Refuse "BUILD.txt says the run was from $runRef, not refs/heads/main" }
    if (-not (Get-Command $Gh -ErrorAction SilentlyContinue)) { Refuse "GitHub's command line (gh) is not installed: install it and sign in (gh auth login). What the run was is asked of GitHub, never taken from BUILD.txt alone." }
    $ErrorActionPreference = 'Continue'
    & $Gh auth status *> $null
    $signedIn = $LASTEXITCODE
    $answer = (& $Gh run view $runId --repo $repository --json headBranch,headSha,event,workflowName,conclusion,displayTitle 2>$null) -join "`n"
    $answered = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    if ($signedIn -ne 0) { Refuse "gh is not signed in to GitHub (gh auth login): what the run was is asked of GitHub" }
    if ($answered -ne 0 -or $answer.Trim() -eq '') { Refuse "GitHub gave no answer for run $runId of $repository" }
    $facts = $answer | ConvertFrom-Json
    if ($facts.workflowName -ne $workflow) { Refuse "run $runId is GitHub's '$($facts.workflowName)', not the package workflow ($workflow)" }
    if ($facts.event -ne 'workflow_dispatch') { Refuse "run $runId was started by '$($facts.event)', not by hand (workflow_dispatch)" }
    if ($facts.headBranch -ne 'main') { Refuse "GitHub says run $runId was on branch '$($facts.headBranch)', not main" }
    # The run's own commit is the package's, or (input "commit") a commit of main whose run name,
    # which GitHub makes from the inputs, ends with the package's commit.
    $runSha = "$($facts.headSha)"
    $other = $runSha -ne $commit
    if ($other) {
        if ($runSha -notmatch '^[0-9a-f]{40}$') { Refuse "GitHub gave no commit for run $runId" }
        if (-not "$($facts.displayTitle)".EndsWith(" of $commit")) { Refuse "GitHub says run $runId built $runSha, BUILD.txt says $commit, and the run's name ('$($facts.displayTitle)') does not name it" }
        $kind = if ($release) { '(release)' } else { '(test)' }
        if (-not "$($facts.displayTitle)".Contains(" $kind of ")) { Refuse "the run's name ('$($facts.displayTitle)') does not say $kind" }
    }
    if ($facts.conclusion -ne 'success') { Refuse "GitHub says run $runId ended '$($facts.conclusion)', not success" }
    # (GitHub's digest of the artifact is of the zip it keeps, not of the archive inside it, so it
    # cannot be compared with the archive's SHA256: the .sha256 file came from the same run.)
    & git -C $root fetch --quiet origin main
    if ($LASTEXITCODE -ne 0) { Refuse "could not ask origin for its main branch (git fetch)" }
    & git -C $root merge-base --is-ancestor $commit refs/remotes/origin/main
    if ($LASTEXITCODE -ne 0) { Refuse "the source commit $commit is not on origin's main" }
    if ($other) {
        & git -C $root merge-base --is-ancestor $runSha refs/remotes/origin/main
        if ($LASTEXITCODE -ne 0) { Refuse "the run's own commit $runSha is not on origin's main" }
    }

    # 5. The check against the game's own program (a package built where the game is gets it there).
    if ($Checker -eq '') {
        & cargo build --release --locked --quiet --manifest-path (Join-Path $root 'scripts\package-check\Cargo.toml')
        if ($LASTEXITCODE -ne 0) { Refuse "package-check did not build" }
        $targetDir = $env:CARGO_TARGET_DIR
        if (-not $targetDir) { $targetDir = Join-Path $root 'scripts\package-check\target' }
        $Checker = Join-Path $targetDir 'release\package-check.exe'
        if (-not $onWindows) { $Checker = Join-Path $targetDir 'release/package-check' }
    }
    if (-not (Test-Path -LiteralPath $Checker -PathType Leaf)) { Refuse "no package-check at $Checker" }
    # (Its error output read as text: Windows PowerShell would stop on it as an error record.)
    $ErrorActionPreference = 'Continue'
    $checkArguments = @($package, '--game', $Game, '--max-run', '4096')
    if ($release) { $checkArguments += @('--crash-reports', $CrashReports) }
    $output = @(& $Checker @checkArguments 2>&1 | ForEach-Object { "$_" })
    $status = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    $output | ForEach-Object { Write-Host $_ }
    if ($status -ne 0) { Refuse "package-check found something or could not check (status $status)" }
    # Each program (the game program first, the launcher last) compared with the game.
    $programLines = @()
    foreach ($program in $programs.Keys) {
        $pattern = '(^|[\\/])' + ([regex]::Escape($program) -replace '/', '[\\/]') + ': [0-9]+ bytes, shares .* longest ([0-9]+)$'
        $line = $output | Where-Object { $_ -match $pattern } | Select-Object -First 1
        if (-not $line) { Refuse "package-check's output names no $($program): it was not compared with the game" }
        $null = $line -match $pattern
        if ([int]$Matches[2] -gt 4096) { Refuse "$program's longest run shared with the game is over 4096 bytes" }
        $programLines += $line.Replace($package, $base)
    }
    $filesLine = $output | Where-Object { $_ -match '^[0-9]+ files, [0-9]+ needles: 0 hits$' } | Select-Object -First 1
    if (-not $filesLine) { Refuse "package-check's output has no '0 hits' line" }
    $null = $filesLine -match '^([0-9]+) files'
    if ([int]$Matches[1] -ne $listedFiles) { Refuse "package-check read $($Matches[1]) files, the archive lists $listedFiles" }
}
finally {
    Remove-Item -LiteralPath $work -Recurse -Force
}

$date = (Get-Date).ToUniversalTime().ToString('yyyy-MM-dd')
$text = @(
    "$($title): checked before publishing",
    "",
    "Archive: $name, SHA256 $actual (published exactly as GitHub Actions built it)",
    "$run",
    $(if ($other) { "GitHub confirms: run $runId is the package workflow ($workflow), started by hand on main (the workflow at $runSha, also on main), named '$($facts.displayTitle)' (it packaged the commit below), and it succeeded." } else { "GitHub confirms: run $runId is the package workflow ($workflow), started by hand on main at the commit below, and it succeeded." }),
    "Source commit: $commit (on the project's main branch: https://github.com/$repository/tree/$commit)",
    "",
    "Checked on $date by the project, on $system, with package-check --game --max-run 4096 against",
    "the game's own FalloutNV.exe (only read, not in the package): no data of the game's program is in",
    "the package's programs. Its result:",
    "  $filesLine"
) + ($programLines | ForEach-Object { "  $_" }) + @(
    "",
    "$canDoHeading (from the package's READ ME):"
) + $canDo
[System.IO.File]::WriteAllText($checked, (($text -join "`n") + "`n"), (New-Object System.Text.UTF8Encoding($false)))
Write-Host "check-unix-package: PASSED. Wrote $checked"
exit 0
