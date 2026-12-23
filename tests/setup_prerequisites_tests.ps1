# setup_prerequisites_tests.ps1 - the setup's prerequisite step (Git, Python, Visual Studio's C++ tools) against simulated
# PCs: winget missing, Windows' permission question declined or timed out, a changed download, a restart needed, an
# installer that reports success but the tool is still not seen, winget's "already installed" for a Python without pip
# or a Build Tools install without the C++ tools / incomplete / not listed (two players' reports, 2026-11-11), Visual
# Studio's installer missing, an ARM PC. Nothing is installed: winget, vswhere, the makers' installers and the checks
# are stood in for. Two levels:
#   1. tools\setup_common.ps1's Install-MissingPrerequisites, scenario by scenario;
#   2. setup.ps1 itself, run in a child Windows PowerShell with the stand-ins given as its -Hooks script (dot-sourced
#      after setup_common.ps1, so they replace the real functions): the exact text a player sees.
# Run: powershell -NoProfile -ExecutionPolicy Bypass -File tests\setup_prerequisites_tests.ps1   (exit code 0: all passed)
$ErrorActionPreference = "Stop"
$Root = Split-Path $PSScriptRoot -Parent
# (the report a stopped setup / update writes, tools\setup_report.ps1: into a temp folder, never the Desktop)
$env:TF_REPORT_DIR = Join-Path ([IO.Path]::GetTempPath()) "tfa_test_reports"
New-Item -ItemType Directory -Force $env:TF_REPORT_DIR | Out-Null
$failed = 0
function Check([bool]$ok, [string]$what) {
    if ($ok) { Write-Host "  ok    $what" } else { Write-Host "  FAIL  $what" -ForegroundColor Red; $script:failed++ }
}

# The simulated PC: what is missing, what each install does (its exit code and output, and whether the tool is there
# afterwards), whether winget works, what vswhere lists, whether Python is there without pip.
$StandIns = @'
$global:SimMissing = [System.Collections.Generic.List[string]]::new()
foreach ($n in $env:SIM_MISSING.Split(',')) { if ($n) { $global:SimMissing.Add($n) } }
$global:SimCalls = [System.Collections.Generic.List[string]]::new()
$global:SimVsListed = [bool]$env:SIM_VS_NOCPP
$global:SimSourceFixed = $false
# (TODO 438: winget's source repair, SIM_RESET = its exit code (default 0); after a repair with exit 0 each install uses
# SIM_<TOOL>_AFTER when that is given)
function Repair-WingetSource {
    $global:SimCalls.Add("reset")
    $c = if ($env:SIM_RESET) { [int]$env:SIM_RESET } else { 0 }
    if ($c -eq 0) { $global:SimSourceFixed = $true }
    return @{ Code = $c; Output = "winget source reset: exit code $c" }
}
function Get-WingetProblem { if ($env:SIM_WINGET) { return $env:SIM_WINGET } else { return $null } }
function Get-MissingPrerequisites { return @($global:SimMissing) }
function Update-PathFromRegistry { }
function Get-VsUnknownToCmake { return @() }
function Get-PythonFindings { return "sim: python findings" }
function Get-VsFindings { return "sim: vs findings" }
function Write-PrerequisiteEvidence([string]$When) { Write-Host "sim evidence ($When)" }
# (a Python 3.11+ there without pip: SIM_PY_NOPIP=fixable)
function Repair-PythonPip {
    if ($env:SIM_PY_NOPIP -eq "fixable" -and $global:SimMissing -contains "python") { $global:SimCalls.Add("ensurepip"); [void]$global:SimMissing.Remove("python"); return "C:\Py\python.exe" }
    return $null
}
# (an install vswhere lists: SIM_VS_NOCPP=1 from the start, SIM_VS_LATE=1 only after winget's attempt; SIM_VS_ACTION modify / resume)
function Get-VsToRepair {
    if ($global:SimVsListed -and $global:SimMissing -contains "vs") {
        $act = if ($env:SIM_VS_ACTION) { $env:SIM_VS_ACTION } else { "modify" }
        return @([pscustomobject]@{ Path = "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools"; Action = $act })
    }
    return @()
}
function Get-VsWithoutCpp { return @(Get-VsToRepair | ForEach-Object { $_.Path }) }
function Install-VsCppTools([string]$Path, [string]$Action = "modify") {
    $global:SimCalls.Add($Action)
    $code = [int]$env:SIM_VS_MODIFY
    if ($code -eq 0 -or $code -eq 3010) { [void]$global:SimMissing.Remove("vs") }
    return $code
}
# (the maker's own installer: SIM_DIRECT_<TOOL> = "<code>|<installed 0/1>"; default: it fails, 1603)
function Invoke-DirectInstall([string]$Tool, [string]$Path = "") {
    $global:SimCalls.Add("direct-$Tool")
    $spec = [Environment]::GetEnvironmentVariable("SIM_DIRECT_" + $Tool.ToUpper())
    if (-not $spec) { $spec = "1603|0" }
    $p = $spec.Split('|')
    if ($p[1] -eq "1") { [void]$global:SimMissing.Remove($Tool) }
    return @{ Code = [int]$p[0]; Output = "Installer failed with exit code: $($p[0])" }
}
function Invoke-PrerequisiteCommand([string]$CommandLine) {
    $tool = if ($CommandLine -match "Git\.Git") { "git" } elseif ($CommandLine -match "Python") { "python" } else { "vs" }
    $global:SimCalls.Add($tool)
    if ($tool -eq "vs" -and $env:SIM_VS_LATE) { $global:SimVsListed = $true }
    $spec = [Environment]::GetEnvironmentVariable("SIM_" + $tool.ToUpper())   # "<code>|<output>|<installed 0/1>"
    $after = [Environment]::GetEnvironmentVariable("SIM_" + $tool.ToUpper() + "_AFTER")
    if ($global:SimSourceFixed -and $after) { $spec = $after }
    if (-not $spec) { $spec = "0|Successfully installed|1" }
    $p = $spec.Split('|')
    if ($p[2] -eq "1") { [void]$global:SimMissing.Remove($tool) }
    Write-Host $p[1].Replace('\n', "`n")
    return @{ Code = [int]$p[0]; Output = $p[1].Replace('\n', "`n") }
}
'@

# (winget's words on the second player's screenshot)
$already = "-1978335189|Found an existing package already installed. Trying to upgrade the installed package...\nNo available upgrade found.\nNo newer package versions are available from the configured sources.|0"
# (winget's words on a player's screenshot, TODO 438: its source catalogue damaged)
$srcBroken = "-1978335217|Failed when opening source(s); try the 'source reset' command if the problem persists.\nAn unexpected error occurred while executing the command:\n0x8a15000f : Data required by the source is missing|0"
$okInstall = "0|Successfully installed|1"
# (winget's words on a player's screenshot, TODO 1173: 0x8a150086)
$zeroBytes = "-1978335098|Downloading https://www.python.org/ftp/python/3.12.10/python-3.12.10-amd64.exe
Downloaded zero byte installer; ensure that your network connection is working properly.|0"
$scenarios = @(
    @{ Name = "everything installs"; Env = @{ SIM_MISSING = "git,python,vs" }
       Expect = { param($r) $r.Still.Count -eq 0 } },
    @{ Name = "no winget: Python and the Build Tools from their makers"; Env = @{ SIM_MISSING = "python,vs"; SIM_WINGET = "winget is not installed on this PC"; SIM_DIRECT_PYTHON = "0|1"; SIM_DIRECT_VS = "0|1" }
       Expect = { param($r) $r.Still.Count -eq 0 -and $global:SimCalls -contains "direct-python" -and $global:SimCalls -contains "direct-vs" -and $global:SimCalls -notcontains "vs" } },
    @{ Name = "no winget and the makers' installers fail: App Installer + every link"; Env = @{ SIM_MISSING = "python,vs"; SIM_WINGET = "winget is not installed on this PC" }
       Expect = { param($r) $r.Still.Count -eq 2 -and ($r.Report -join "`n") -match "App Installer" -and ($r.Report -join "`n") -match "python.org" -and
                  ($r.Report -join "`n") -match "visual-cpp-build-tools" } },
    @{ Name = "permission declined / timed out (Reddit player): no second try, click Yes"; Env = @{ SIM_MISSING = "python,vs"; SIM_PYTHON = "-1978335226|Installer failed with exit code: 2|0"; SIM_VS = "-1978335226|Installer failed with exit code: 1223|0" }
       Expect = { param($r) $r.Still.Count -eq 2 -and (($r.Report -join "`n") -split "click Yes").Count -eq 3 -and -not $r.Retry -and $global:SimCalls -notcontains "direct-vs" } },
    @{ Name = "Build Tools download changed (hash mismatch): Microsoft's bootstrapper instead"; Env = @{ SIM_MISSING = "vs"; SIM_VS = "-1978335215|Installer hash does not match; this cannot be overridden when running as admin|0"; SIM_DIRECT_VS = "0|1" }
       Expect = { param($r) $r.Still.Count -eq 0 -and $global:SimCalls -contains "direct-vs" } },
    @{ Name = "Build Tools installed, restart needed"; Env = @{ SIM_MISSING = "vs"; SIM_VS = "-1978335226|Installer failed with exit code: 3010|0" }
       Expect = { param($r) $r.Restart -and ($r.Report -join "`n") -match "restart" } },
    @{ Name = "installer says success, tool not seen yet (PATH)"; Env = @{ SIM_MISSING = "python"; SIM_PYTHON = "0|Successfully installed|0" }
       Expect = { param($r) $r.Retry -and ($r.Report -join "`n") -match "does not see it yet" } },
    @{ Name = "Discord player: a Python without pip -> ensurepip, no winget call"; Env = @{ SIM_MISSING = "python"; SIM_PY_NOPIP = "fixable" }
       Expect = { param($r) $r.Still.Count -eq 0 -and $global:SimCalls -contains "ensurepip" -and $global:SimCalls -notcontains "python" } },
    @{ Name = "Discord player: Python 'already installed', not repairable -> python.org installer"; Env = @{ SIM_MISSING = "python"; SIM_PYTHON = $already; SIM_DIRECT_PYTHON = "0|1" }
       Expect = { param($r) $r.Still.Count -eq 0 -and $global:SimCalls -contains "direct-python" } },
    @{ Name = "Discord player: an INCOMPLETE Build Tools install -> resume"; Env = @{ SIM_MISSING = "vs"; SIM_VS_NOCPP = "1"; SIM_VS_ACTION = "resume"; SIM_VS_MODIFY = "0" }
       Expect = { param($r) $r.Still.Count -eq 0 -and $global:SimCalls -contains "resume" -and $global:SimCalls -notcontains "vs" } },
    @{ Name = "Discord player: Build Tools 'already installed', listed after winget -> modify"; Env = @{ SIM_MISSING = "vs"; SIM_VS = $already; SIM_VS_LATE = "1"; SIM_VS_MODIFY = "0" }
       Expect = { param($r) $r.Still.Count -eq 0 -and $global:SimCalls -contains "vs" -and $global:SimCalls -contains "modify" } },
    @{ Name = "Discord player: Build Tools 'already installed', never listed -> bootstrapper modify"; Env = @{ SIM_MISSING = "vs"; SIM_VS = $already; SIM_DIRECT_VS = "0|1" }
       Expect = { param($r) $r.Still.Count -eq 0 -and $global:SimCalls -contains "direct-vs" } },
    @{ Name = "Discord player, nothing works: findings + Modify steps in the report"; Env = @{ SIM_MISSING = "python,vs"; SIM_PYTHON = $already; SIM_VS = $already }
       Expect = { param($r) $r.Still.Count -eq 2 -and ($r.Report -join "`n") -match "sim: python findings" -and ($r.Report -join "`n") -match "sim: vs findings" -and
                  ($r.Report -join "`n") -match "press Modify" -and ($r.Report -join "`n") -match "Add python.exe to PATH" } },
    @{ Name = "Visual Studio without C++: modify, permission declined"; Env = @{ SIM_MISSING = "vs"; SIM_VS_NOCPP = "1"; SIM_VS_MODIFY = "1223" }
       Expect = { param($r) $global:SimCalls -contains "modify" -and $global:SimCalls -notcontains "vs" -and ($r.Report -join "`n") -match "click Yes" } },
    @{ Name = "Visual Studio without C++: modify works"; Env = @{ SIM_MISSING = "vs"; SIM_VS_NOCPP = "1"; SIM_VS_MODIFY = "0" }
       Expect = { param($r) $r.Still.Count -eq 0 } },
    @{ Name = "Visual Studio's installer missing (modify -1): the bootstrapper repairs it"; Env = @{ SIM_MISSING = "vs"; SIM_VS_NOCPP = "1"; SIM_VS_MODIFY = "-1"; SIM_DIRECT_VS = "0|1" }
       Expect = { param($r) $r.Still.Count -eq 0 -and $global:SimCalls -contains "direct-vs" } },
    @{ Name = "winget's source broken"; Env = @{ SIM_MISSING = "git"; SIM_GIT = "-1978335217|Failed when searching source: winget\nAn unexpected error occurred while executing the command: 0x8a15000f|0" }
       Expect = { param($r) ($r.Report -join "`n") -match "source reset" -and ($r.Report -join "`n") -match "git-scm.com" } },
    @{ Name = "TODO 438: source damaged, repaired once, every install tried again and works"; Env = @{ SIM_MISSING = "git,python,vs"; SIM_GIT = $srcBroken; SIM_PYTHON = $srcBroken; SIM_VS = $srcBroken
                 SIM_GIT_AFTER = $okInstall; SIM_PYTHON_AFTER = $okInstall; SIM_VS_AFTER = $okInstall }
       Expect = { param($r) $r.Still.Count -eq 0 -and ($global:SimCalls -join ",") -eq "git,reset,git,python,vs" } },
    @{ Name = "TODO 438: repair declined: Python and the Build Tools from their makers, Git by hand, how to repair"; Env = @{ SIM_MISSING = "git,python,vs"; SIM_GIT = $srcBroken; SIM_RESET = "1223"; SIM_DIRECT_PYTHON = "0|1"; SIM_DIRECT_VS = "0|1" }
       Expect = { param($r) ($r.Still -join ",") -eq "git" -and ($global:SimCalls -join ",") -eq "git,reset,direct-python,direct-vs" -and
                  ($r.Report -join "`n") -match "Terminal \(Admin\)" -and ($r.Report -join "`n") -match "winget source reset --force" -and
                  ($r.Report -join "`n") -match "permission was not given" -and ($r.Report -join "`n") -match "git-scm.com" } },
    @{ Name = "TODO 438: repaired but still damaged: no second repair, makers' installers, how to repair"; Env = @{ SIM_MISSING = "git,python"; SIM_GIT = $srcBroken; SIM_DIRECT_PYTHON = "1603|0" }
       Expect = { param($r) $r.Still.Count -eq 2 -and ($global:SimCalls -join ",") -eq "git,reset,git,direct-python" -and
                  (($r.Report -join "`n") -split "Terminal \(Admin\)").Count -eq 3 -and ($r.Report -join "`n") -match "python.org" } },
    @{ Name = "TODO 438: the repair fixes the source, the install then fails for another reason: that reason is shown"; Env = @{ SIM_MISSING = "vs"; SIM_VS = $srcBroken; SIM_VS_AFTER = "-1978335226|Installer failed with exit code: 3010|0" }
       Expect = { param($r) $r.Restart -and ($r.Report -join "`n") -notmatch "Terminal \(Admin\)" } },
    @{ Name = "TODO 443: the Build Tools' installer ends with 2147942512 (0x80070070, disk full): said in plain words, no cast error"
       Env = @{ SIM_MISSING = "vs"; SIM_VS = "-1978335226|Starting package install...\nInstaller failed with exit code: 2147942512|0" }
       Expect = { param($r) $r.Still.Count -eq 1 -and ($r.Report -join "`n") -match "not enough free disk space" -and ($r.Report -join "`n") -match "about 7 GB free on Windows' drive" } },
    @{ Name = "TODO 443: winget's code and then the maker's installer's (signed, -2147024784): the last one decides"
       Env = @{ SIM_MISSING = "vs"; SIM_WINGET = "winget is not installed on this PC"; SIM_DIRECT_VS = "-2147024784|0" }
       Expect = { param($r) $global:SimCalls -contains "direct-vs" -and ($r.Report -join "`n") -match "not enough free disk space" } },
    @{ Name = "TODO 443: an unknown code past Int32 (0x80070001 unsigned): shown with its hex, no cast error"
       Env = @{ SIM_MISSING = "vs"; SIM_VS = "-1978335226|Installer failed with exit code: 2147942401|0" }
       Expect = { param($r) ($r.Report -join "`n") -match "exit code 2147942401 \(0x80070001\)" } },
    @{ Name = "TODO 1173: winget's download came empty: Python and the Build Tools from their makers"
       Env = @{ SIM_MISSING = "python,vs"; SIM_PYTHON = $zeroBytes; SIM_VS = $zeroBytes; SIM_DIRECT_PYTHON = "0|1"; SIM_DIRECT_VS = "0|1" }
       Expect = { param($r) $r.Still.Count -eq 0 -and ($global:SimCalls -join ",") -eq "python,direct-python,vs,direct-vs" } },
    @{ Name = "TODO 1173: winget gave up for a reason in another language: the makers' installers too"
       Env = @{ SIM_MISSING = "python"; SIM_PYTHON = "-1978335224|Fehler beim Herunterladen|0"; SIM_DIRECT_PYTHON = "0|1" }
       Expect = { param($r) $r.Still.Count -eq 0 -and ($global:SimCalls -join ",") -eq "python,direct-python" } },
    @{ Name = "TODO 1173: the installer itself ran and failed (winget in another language): not run a second time"
       Env = @{ SIM_MISSING = "vs"; SIM_VS = "-1978335226|Fehler bei der Installation: 1618|0" }
       Expect = { param($r) $r.Still.Count -eq 1 -and ($global:SimCalls -join ",") -eq "vs" } },
    @{ Name = "TODO 1173: winget has no space for the download: no direct download, the disk is named"
       Env = @{ SIM_MISSING = "vs"; SIM_VS = "-2147024784|0x80070070 : There is not enough space on the disk.|0" }
       Expect = { param($r) ($global:SimCalls -join ",") -eq "vs" -and ($r.Report -join "`n") -match "not enough free disk space" } },
    @{ Name = "ARM64 PC"; Env = @{ SIM_MISSING = "vs"; SIM_VS = "1|Installer failed with exit code: 1|0"; PROCESSOR_ARCHITECTURE = "ARM64" }
       Expect = { param($r) ($r.Report -join "`n") -match "ARM" -and ($r.Report -join "`n") -match "exit code 1" } }
)

$simVars = @("SIM_MISSING", "SIM_WINGET", "SIM_GIT", "SIM_PYTHON", "SIM_VS", "SIM_VS_NOCPP", "SIM_VS_MODIFY", "SIM_VS_ACTION", "SIM_VS_LATE",
             "SIM_PY_NOPIP", "SIM_DIRECT_PYTHON", "SIM_DIRECT_VS", "SIM_RESET", "SIM_GIT_AFTER", "SIM_PYTHON_AFTER", "SIM_VS_AFTER")
$arch = $env:PROCESSOR_ARCHITECTURE

Write-Host "1. Install-MissingPrerequisites"
. (Join-Path $Root "tools\setup_common.ps1")
foreach ($s in $scenarios) {
    foreach ($v in $simVars) { Remove-Item "Env:$v" -ErrorAction SilentlyContinue }
    $env:PROCESSOR_ARCHITECTURE = $arch
    foreach ($k in $s.Env.Keys) { Set-Item "Env:$k" $s.Env[$k] }
    Invoke-Expression $StandIns
    $r = Install-MissingPrerequisites @($global:SimMissing) 6>$null
    $ok = [bool](& $s.Expect $r)
    Check $ok $s.Name
    if (-not $ok) { Write-Host ("        calls: " + ($global:SimCalls -join ",") + "; still: " + ($r.Still -join ",") + "; report:`n        " + ($r.Report -join "`n        ")) }
}
$env:PROCESSOR_ARCHITECTURE = $arch

Write-Host "2. setup.ps1 (the text a player sees)"
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("tfa_setup_sim_" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory $tmp | Out-Null
try {
    $hooks = Join-Path $tmp "standins.ps1"; Set-Content $hooks $StandIns
    $iso = Join-Path $tmp "disc.iso"; Set-Content $iso "x"
    # (a copy of the game folder's scripts: setup.ps1 writes .setup.json beside itself)
    $copy = Join-Path $tmp "port"; New-Item -ItemType Directory "$copy\tools" | Out-Null
    Copy-Item (Join-Path $Root "setup.ps1") $copy; foreach ($t in "setup_common.ps1", "step_log.ps1", "install_layout.ps1") { Copy-Item (Join-Path $Root "tools\$t") "$copy\tools" }   # (what setup.ps1 dot-sources)
    $ps = Join-Path $env:SystemRoot "System32\WindowsPowerShell\v1.0\powershell.exe"   # (the setup program's own PowerShell)
    $cases = @(
        @{ Name = "permission declined: says click Yes, no retry phrase"; Env = @{ SIM_MISSING = "vs"; SIM_VS = "-1978335226|You cancelled the installation.\nInstaller failed with exit code: 2|0" }
           Match = @("still missing: Visual Studio 2022 Build Tools", "click Yes", "nobody answered", "visual-cpp-build-tools", "run the setup again"); NotMatch = @("prerequisites installed") },
        @{ Name = "no winget, makers' installers fail: App Installer and every link"; Env = @{ SIM_MISSING = "git,python,vs"; SIM_WINGET = "winget is not installed on this PC" }
           Match = @("App Installer", "git-scm.com", "python.org", "Add python.exe to PATH", "Desktop development with C\+\+"); NotMatch = @("prerequisites installed") },
        @{ Name = "second player's screen ('already installed' x2): findings + Modify, no retry phrase"; Env = @{ SIM_MISSING = "python,vs"; SIM_PYTHON = $already; SIM_VS = $already }
           Match = @("still missing: Python 3.11 or newer, Visual Studio", "sim evidence \(after the installs\)", "What the setup found", "press Modify", "Add python.exe to PATH"); NotMatch = @("prerequisites installed") },
        @{ Name = "TODO 438: source damaged, repair declined, makers' installers fail: how to repair + every link"; Env = @{ SIM_MISSING = "python,vs"; SIM_PYTHON = $srcBroken; SIM_RESET = "1223" }
           Match = @("still missing: Python 3.11 or newer, Visual Studio", "Terminal \(Admin\)", "winget source reset --force", "python.org", "visual-cpp-build-tools"); NotMatch = @("prerequisites installed") },
        @{ Name = "TODO 443 (a player's screen): disk full 2147942512 - plain words, never 'Cannot convert'"; Env = @{ SIM_MISSING = "vs"; SIM_VS = "-1978335226|Starting package install...\nInstaller failed with exit code: 2147942512|0" }
           Match = @("still missing: Visual Studio 2022 Build Tools", "not enough free disk space", "about 7 GB free on Windows' drive", "even when the game goes on another drive"); NotMatch = @("Cannot convert", "InvalidCastFromStringToInteger", "prerequisites installed") },
        @{ Name = "success but unseen: the retry phrase tfa-setup.exe looks for"; Env = @{ SIM_MISSING = "vs"; SIM_VS = "0|Successfully installed|0" }
           Match = @("prerequisites installed, but not found yet: vs", "restart the PC"); NotMatch = @() }
    )
    foreach ($c in $cases) {
        foreach ($v in $simVars) { Remove-Item "Env:$v" -ErrorAction SilentlyContinue }
        foreach ($k in $c.Env.Keys) { Set-Item "Env:$k" $c.Env[$k] }
        $out = (& $ps -NoProfile -ExecutionPolicy Bypass -File "$copy\setup.ps1" -Iso $iso -InstallPrerequisites -Hooks $hooks 2>&1 | Out-String)
        $code = $LASTEXITCODE
        $ok = ($code -eq 1)
        foreach ($m in $c.Match) { if ($out -notmatch $m) { $ok = $false; Write-Host "        missing: $m" } }
        foreach ($m in $c.NotMatch) { if ($out -match $m) { $ok = $false; Write-Host "        unexpected: $m" } }
        Check $ok "$($c.Name) (exit $code)"
        if (-not $ok) { Write-Host ($out -split "`n" | Select-Object -Last 25 | ForEach-Object { "        | $_" }) }
    }
} finally {
    foreach ($v in $simVars) { Remove-Item "Env:$v" -ErrorAction SilentlyContinue }
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}

Write-Host "2b. exit codes past Int32 (TODO 443)"
. (Join-Path $Root "tools\setup_common.ps1")
Check ((ConvertTo-ExitCode "2147942512") -eq -2147024784) "2147942512 (unsigned) -> -2147024784"
Check ((ConvertTo-ExitCode "-2147024784") -eq -2147024784) "-2147024784 (signed) as it is"
Check ((ConvertTo-ExitCode "0x80070070") -eq -2147024784) "0x80070070 (hex)"
Check ((ConvertTo-ExitCode 3010) -eq 3010 -and (ConvertTo-ExitCode "4294967295") -eq -1) "small codes and 0xFFFFFFFF"
Check ($null -eq (ConvertTo-ExitCode "4294967296") -and $null -eq (ConvertTo-ExitCode "abc") -and $null -eq (ConvertTo-ExitCode "99999999999999999999999")) "out of range or not a number: null, no error"
Check ((Format-ExitCode -2147024784) -eq "2147942512 (0x80070070)" -and (Format-ExitCode 1603) -eq "1603") "the code as a player sees it"
Check ((Get-InstallFailureMeaning "2147942512" "") -match "not enough free disk space") "the meaning from text past Int32 (the old [int] parameter threw)"
Check ((Get-InstallFailureMeaning 0 "Installer failed with exit code: 0x80070070") -match "not enough free disk space") "hex in the installer's line"
Check ((Get-InstallFailureMeaning 5003 "") -match "could not download") "5003: no download"
Check ((Get-InstallFailureMeaning 1618 "") -match "another program was installing") "1618: another install running"
Check ((Get-InstallFailureMeaning 1 "") -eq "") "an unknown code: nothing made up"
Check ((Test-WingetSourceBroken "Installer failed with exit code: 2316632079")) "winget's source code printed unsigned (0x8a15000f)"

Write-Host "2c. a download that fails is said as that (TODO 1173)"
Check ((Get-InstallFailureMeaning -1978335098 "Downloaded zero byte installer; ensure that your network connection is working properly.") -match "the download failed.*VPN.*proxy.*antivirus") "winget's empty download"
Check ((Get-InstallFailureMeaning -1978335224 "") -match "the download failed" -and (Get-InstallFailureMeaning -1978335215 "") -match "download changed") "0x8a150008 = the download failed, 0x8a150011 = it changed"
Check (-not (Test-DownloadFailed 1 "Downloaded zero byte installer`nInstaller failed with exit code: 1603")) "an installer that ran after all: its own code counts"
# (the real Invoke-DirectInstall, the web stood in for; nothing may be started)
function Start-Process { throw "started" }
function Invoke-WebRequest { param([switch]$UseBasicParsing, $Uri, $OutFile) & $script:SimWeb $OutFile }
foreach ($t in "python", "vs") {
    $script:SimWeb = { param($f) [IO.File]::WriteAllBytes($f, [byte[]]@()) }
    $r = Invoke-DirectInstall $t
    Check ($r.Code -eq -1 -and (Get-InstallFailureMeaning $r.Code $r.Output) -match "the download failed") "${t}: an empty file: $($r.Output)"
    $script:SimWeb = { param($f) throw [Net.WebException]::new("The remote name could not be resolved") }
    $r = Invoke-DirectInstall $t
    Check ($r.Code -eq -1 -and (Get-InstallFailureMeaning $r.Code $r.Output) -match "the download failed") "${t}: no connection: $($r.Output)"
    $script:SimWeb = { param($f) [IO.File]::WriteAllText($f, "<html>Please sign in</html>") }
    $r = Invoke-DirectInstall $t
    Check ($r.Code -eq -1 -and (Get-InstallFailureMeaning $r.Code $r.Output) -match "not the maker's signed installer") "${t}: a proxy's page instead of the file: $($r.Output)"
}
Remove-Item Function:\Start-Process, Function:\Invoke-WebRequest

Write-Host "3. an antivirus taking a program built on this PC (build.ps1)"
# (build.ps1's own functions, taken out of it by the PowerShell parser: running it would build)
$ast = [System.Management.Automation.Language.Parser]::ParseFile((Join-Path $Root "build.ps1"), [ref]$null, [ref]$null)
$defs = $ast.FindAll({ param($n) ($n -is [System.Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -in "Get-AntivirusBlockMessage", "Test-AntivirusBlock", "Assert-NotBlocked", "Test-SmartAppBlock", "Get-SmartAppBlockMessage") -or
                               ($n -is [System.Management.Automation.Language.AssignmentStatementAst] -and $n.Left.Extent.Text -eq '$BuiltHere') }, $true)
$Root0 = $Root
$Root = "C:\Games\TFA\transformers-armada-recomp"
foreach ($d in $defs) { Invoke-Expression $d.Extent.Text }
$an = Join-Path ([IO.Path]::GetTempPath()) "ps2_analyzer.exe"; Set-Content $an "x"
$gone = "C:\nowhere\ps2_recomp.exe"
Check (Test-AntivirusBlock $gone 0 "") "a built program gone right after the build"
Check (Test-AntivirusBlock $an 225 "") "exit 225 (ERROR_VIRUS_INFECTED)"
Check (Test-AntivirusBlock $an -1073739514 "") "0xC0000906 (STATUS_VIRUS_INFECTED)"
Check (Test-AntivirusBlock $an -1 "Program 'ps2_analyzer.exe' failed to run: Operation did not complete successfully because the file contains a virus or potentially unwanted software") "PowerShell's 'contains a virus' when starting it"
Check (-not (Test-AntivirusBlock $an 1 "")) "an ordinary failure (exit 1) is not taken for an antivirus"
Check (-not (Test-AntivirusBlock "C:\nowhere\cmake.exe" 0 "")) "only programs built here are judged"
$msg = Get-AntivirusBlockMessage $an
Check ($msg.Contains("Your antivirus blocked ps2_analyzer.exe. It is built on your PC from the open-source code in C:\Games\TFA\transformers-armada-recomp\PS2Recomp\ps2xAnalyzer") -and
       $msg.Contains("Don't turn the antivirus off: add the game folder (C:\Games\TFA\transformers-armada-recomp) as an exclusion") -and $msg.Contains("finished steps are kept")) "the message"
$threw = $null; try { Assert-NotBlocked $gone } catch { $threw = "$_" }
Check ([regex]::Match("$threw", "Your antivirus blocked (\S+?\.exe)\.").Groups[1].Value -eq "ps2_recomp.exe") "setup.ps1 recognises the message (its regex)"
Remove-Item $an
$Root = $Root0

Write-Host "4. which Visual Studio builds, and the compiler named in the log (build.ps1, TODO 407)"
$defs = $ast.FindAll({ param($n) ($n -is [System.Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -in "ConvertTo-VsCppInstances", "Select-VsInstances", "Get-CompilerReport", "Get-VsCppInstances", "Get-GeneratorArgs") -or
                               ($n -is [System.Management.Automation.Language.AssignmentStatementAst] -and $n.Left.Extent.Text -in '$TestedVsMajor', '$MinVsVersion') }, $true)
foreach ($d in $defs) { Invoke-Expression $d.Extent.Text }
$vsJson = @'
[{"installationPath":"C:/VS/2026","installationVersion":"18.3.11312.210","displayName":"Visual Studio Community 2026","catalog":{"productDisplayVersion":"18.3.0"}},
 {"installationPath":"C:/VS/2022","installationVersion":"17.14.36717.8","displayName":"Visual Studio Build Tools 2022","catalog":{"productDisplayVersion":"17.14.20"}},
 {"installationPath":"C:/VS/2019","installationVersion":"16.11.36631.11","displayName":"Visual Studio Community 2019","catalog":{"productDisplayVersion":"16.11.53"}}]
'@
$list = @($vsJson | ConvertFrom-Json | ForEach-Object { $_ })
$helpNew = "Generators`n  Visual Studio 18 2026        = Generates Visual Studio 2026 project files.`n  Visual Studio 17 2022`n  Visual Studio 16 2019"
$helpOld = "Generators`n  Visual Studio 17 2022`n  Visual Studio 16 2019"
$all = @(ConvertTo-VsCppInstances $list $helpNew)
$sel = @(Select-VsInstances $all)
Check ($sel.Count -eq 3 -and $sel[0].Major -eq 17 -and $sel[1].Major -eq 18 -and $sel[2].Major -eq 16) "2026 + 2022 + 2019: Visual Studio 2022 first (built and tested with it), then the newest"
Check ($sel[0].Name -eq "Visual Studio Build Tools 2022" -and $sel[0].Shown -eq "17.14.20" -and $sel[0].Generator -eq "Visual Studio 17 2022") "its name, shown version and generator"
$only26 = @(ConvertTo-VsCppInstances @($list[0]) $helpNew)
Check (@(Select-VsInstances $only26)[0].Major -eq 18) "2026 alone: 2026"
$old = @(ConvertTo-VsCppInstances @($list[0]) $helpOld)
Check ($old.Count -eq 1 -and -not $old[0].Known -and @(Select-VsInstances $old).Count -eq 0) "2026 alone with a CMake from before it: not usable (build.ps1 then says to update CMake)"
$future = @(ConvertTo-VsCppInstances @([pscustomobject]@{ installationPath = "C:\VS\X"; installationVersion = "19.0.1.2"; displayName = "Visual Studio 2028" }) $helpNew)
Check ($future.Count -eq 1 -and -not $future[0].Known -and $future[0].Generator -eq "Visual Studio 19") "an unknown later major: listed, not known"
# (hotfix) Visual Studio 2017 (a player's: MSVC 19.16, fmt's format.h stopped at C1012) and early 2019s are too old: never chosen.
$help17 = "$helpNew`n  Visual Studio 15 2017"
$vs2017 = [pscustomobject]@{ installationPath = "C:/VS/2017"; installationVersion = "15.9.37202.16"; displayName = "Visual Studio Community 2017"; catalog = [pscustomobject]@{ productDisplayVersion = "15.9.69" } }
$vs2019old = [pscustomobject]@{ installationPath = "C:/VS/2019old"; installationVersion = "16.9.31313.79"; displayName = "Visual Studio Community 2019" }
$with17 = @(ConvertTo-VsCppInstances @($vs2017, $list[1]) $help17)
Check (@($with17 | Where-Object { $_.TooOld }).Count -eq 1 -and @(Select-VsInstances $with17).Count -eq 1 -and @(Select-VsInstances $with17)[0].Major -eq 17) "2017 + 2022: 2022, never 2017"
$only17 = @(ConvertTo-VsCppInstances @($vs2017) $help17)
Check ($only17[0].TooOld -and $only17[0].Known -and @(Select-VsInstances $only17).Count -eq 0) "2017 alone: known to CMake, but too old: not usable"
$early19 = @(ConvertTo-VsCppInstances @($vs2019old, $list[2]) $help17)
Check (@(Select-VsInstances $early19).Count -eq 1 -and @(Select-VsInstances $early19)[0].Version -eq [version]"16.11.36631.11") "2019 16.9 + 2019 16.11: only 16.11"
Check (-not @(ConvertTo-VsCppInstances @($list[2]) $help17)[0].TooOld) "2019 16.11 itself: new enough"
# build.ps1's generator choice with only 2017: it stops at once, in plain words, before any compile
$Generator = $null
function Get-VsAllCpp { $script:SimVsAll }
$script:SimVsAll = $only17
$msg = ""
try { $null = Get-GeneratorArgs (Join-Path ([IO.Path]::GetTempPath()) "tcvs_none_$PID") } catch { $msg = "$($_.Exception.Message)" }
Check ($msg -match "Visual Studio Community 2017 15\.9\.69 is too old to build the game" -and $msg -match "installs Visual Studio 2022's Build Tools") "2017 alone: the build stops before compiling: $msg"
$script:SimVsAll = $with17
$genA = @(Get-GeneratorArgs (Join-Path ([IO.Path]::GetTempPath()) "tcvs_none_$PID"))
Check (($genA -join " ") -eq "-A x64 -G Visual Studio 17 2022 -DCMAKE_GENERATOR_INSTANCE=C:/VS/2022") "2017 + 2022: the 2022 generator and folder given to CMake explicitly: $($genA -join ' ')"
# a build folder set up with 2017 (a failed build): set up again with 2022
$dir17 = Join-Path ([IO.Path]::GetTempPath()) "tcvs17_$PID"
New-Item -ItemType Directory -Force (Join-Path $dir17 "CMakeFiles") | Out-Null
Set-Content (Join-Path $dir17 "CMakeCache.txt") @("CMAKE_GENERATOR:INTERNAL=Visual Studio 15 2017", "CMAKE_GENERATOR_INSTANCE:UNINITIALIZED=C:\VS\2017")
$genB = @(Get-GeneratorArgs $dir17)
Check (($genB -join " ") -match "Visual Studio 17 2022" -and -not (Test-Path (Join-Path $dir17 "CMakeCache.txt"))) "a folder set up with 2017: its cache cleared, set up again with 2022"
Remove-Item -Recurse -Force $dir17
Remove-Item Function:\Get-VsAllCpp
# (a build folder as CMake leaves it: the cache and the compiler file of its compiler test)
$dir = Join-Path ([IO.Path]::GetTempPath()) "tc407_$PID"
New-Item -ItemType Directory -Force (Join-Path $dir "CMakeFiles\4.1.2") | Out-Null
Set-Content (Join-Path $dir "CMakeCache.txt") @("CMAKE_GENERATOR:INTERNAL=Visual Studio 17 2022", "CMAKE_GENERATOR_INSTANCE:UNINITIALIZED=C:\VS\2022",
    "CMAKE_COMMAND:INTERNAL=C:/Home/AppData/Roaming/Python/Python312/site-packages/cmake/data/bin/cmake.exe",
    "CMAKE_CACHE_MAJOR_VERSION:INTERNAL=4", "CMAKE_CACHE_MINOR_VERSION:INTERNAL=1", "CMAKE_CACHE_PATCH_VERSION:INTERNAL=2")
Set-Content (Join-Path $dir "CMakeFiles\4.1.2\CMakeCXXCompiler.cmake") @('set(CMAKE_CXX_COMPILER "C:/VS/2022/VC/Tools/MSVC/14.44.35207/bin/Hostx64/x64/cl.exe")',
    'set(CMAKE_CXX_COMPILER_ID "MSVC")', 'set(CMAKE_CXX_COMPILER_VERSION "19.44.35229.0")')
$rep = Get-CompilerReport $dir $all
Check ($rep -eq "Visual Studio Build Tools 2022 17.14.20, MSVC 19.44.35229.0 (tools 14.44.35207, Hostx64), CMake 4.1.2 (pip)") "the log line: $rep"
$rep2 = Get-CompilerReport $dir @()
Check ($rep2.StartsWith("Visual Studio 17 2022 (C:\VS\2022), MSVC 19.44.35229.0")) "no vswhere entry for it: the generator and the folder"
Check ((Get-CompilerReport (Join-Path $dir "none") $all) -eq "") "a folder not set up: nothing"
Remove-Item -Recurse -Force $dir
# (setup.ps1's CMake check: setup_common.ps1's own function, given the list and the help text)
. (Join-Path $Root "tools\setup_common.ps1")
Check (@(Get-VsUnknownToCmake @($list[0]) $helpOld).Count -eq 1) "setup: Visual Studio 2026 alone, CMake from before it: update CMake"
Check (@(Get-VsUnknownToCmake @($list[0]) $helpNew).Count -eq 0) "setup: Visual Studio 2026 alone, CMake that knows it: nothing to do"
Check (@(Get-VsUnknownToCmake $list $helpOld).Count -eq 0) "setup: 2026 + 2022 with the older CMake: 2022 is usable, nothing to do"
Check (@(Get-VsUnknownToCmake @() $helpOld).Count -eq 0) "setup: no Visual Studio: nothing here (the prerequisite step's)"
# (0.8.5 hotfix) Called the way setup.ps1 calls it - with no help text - the function must ask cmake itself. A [string]
# parameter turned the missing help text into "" (never $null), so no CMake ever "knew" any Visual Studio and the setup
# stopped at Tools on every PC with Visual Studio (0.8.3 and 0.8.4).
Check ((Get-Command Get-VsUnknownToCmake).Parameters["CMakeHelp"].ParameterType -ne [string]) "setup: the CMake help text parameter is not a [string] (a missing one must stay null)"
# (hotfix) The setup never repairs a Visual Studio too old for the game (adding the C++ tools to 2017 would not help): it
# installs the 2022 Build Tools instead. Get-VsInstances stood in for (what vswhere lists).
function Get-VsInstances { $script:SimInst }
function Test-WindowsSdk { $true }
$script:SimInst = @([pscustomobject]@{ Path = "C:\VS\2017"; Complete = $true; Cpp = $false; Version = [version]"15.9.37202.16"; TooOld = $true })
Check (@(Get-VsToRepair).Count -eq 0) "setup: 2017 without the C++ tools: not repaired (the 2022 Build Tools are installed)"
$script:SimInst = @([pscustomobject]@{ Path = "C:\VS\2017"; Complete = $false; Cpp = $true; Version = [version]"15.9.37202.16"; TooOld = $true },
                    [pscustomobject]@{ Path = "C:\VS\2022"; Complete = $true; Cpp = $false; Version = [version]"17.14.36717.8"; TooOld = $false })
$rep17 = @(Get-VsToRepair)
Check ($rep17.Count -eq 1 -and $rep17[0].Path -eq "C:\VS\2022" -and $rep17[0].Action -eq "modify") "setup: incomplete 2017 + 2022 without C++: only 2022 repaired"
Check ((Get-VsMinVersion) -eq [version]"16.11") "setup and build agree on the oldest Visual Studio: 2019 16.11"

Write-Host "5. the Microsoft Store's Python is never used (TODO 444)"
. (Join-Path $Root "tools\setup_common.ps1")
Check (Test-StorePythonPath "C:\Program Files\WindowsApps\PythonSoftwareFoundation.Python.3.13_3.13.3824.0_x64__qbz5n2kfra8p0\python3.13.exe") "the Store Python's real exe (a player's screen)"
Check (Test-StorePythonPath "D:\Profiles\player\AppData\Local\Microsoft\WindowsApps\python.exe") "Windows' Store shortcut"
Check (-not (Test-StorePythonPath "D:\Profiles\player\AppData\Local\Programs\Python\Python312\python.exe")) "a normal per-user Python"
Check (-not (Test-StorePythonPath "D:\MyWindowsAppsBackup\python.exe")) "a folder that only contains the word"
# A stand-in py launcher (py.cmd first on PATH) that names a Store Python, as the real launcher and the registry do on
# such a PC; the exe exists, so only the WindowsApps rule keeps it out.
$fake = Join-Path ([IO.Path]::GetTempPath()) ("tfa_store_" + [guid]::NewGuid().ToString("N").Substring(0, 8))
$storeDir = Join-Path $fake "Program Files\WindowsApps\PythonSoftwareFoundation.Python.3.13_3.13.3824.0_x64__qbz5n2kfra8p0"
New-Item -ItemType Directory -Force $storeDir, (Join-Path $fake "bin"), (Join-Path $fake "only") | Out-Null
$storeExe = Join-Path $storeDir "python3.13.exe"; Set-Content -LiteralPath $storeExe "x"
Set-Content -LiteralPath (Join-Path $fake "bin\py.cmd") "@echo off`r`nif ""%1""==""-0p"" (echo  -V:3.13 *        $storeExe) else (echo $storeExe)"
$savePath = $env:PATH; $savePF = $env:ProgramFiles; $saveTF = $env:TF_PYTHON
try {
    $env:PATH = (Join-Path $fake "bin") + ";" + $savePath
    $cands = @(Get-PythonCandidates)
    Check ((@($cands | Where-Object { $_ -like "*\WindowsApps\*" }).Count -eq 0) -and (@($script:SkippedStorePythons) -contains $storeExe)) "the py launcher names the Store Python: not a candidate, noted as skipped"
    Check ((Get-PythonFindings) -match "Microsoft Store's Python, never used") "the findings in the log say why it was left out"
    Check ((Find-Python) -notlike "*\WindowsApps\*") "Find-Python never returns it"
    # build.ps1's own choice (its function, from its syntax tree)
    $ast2 = [System.Management.Automation.Language.Parser]::ParseFile((Join-Path $Root "build.ps1"), [ref]$null, [ref]$null)
    $f = $ast2.FindAll({ param($n) $n -is [System.Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq "Resolve-BuildPython" }, $true)
    foreach ($d in $f) { Invoke-Expression $d.Extent.Text }
    $real = Find-Python
    if ($real) {
        Check ((Resolve-BuildPython $real) -eq $real) "build.ps1 runs the exact python the setup chose (TF_PYTHON)"
        Check ((Resolve-BuildPython $storeExe) -notlike "*\WindowsApps\*") "build.ps1 given a Store Python: takes another"
    } else { Write-Host "  skip  no real Python on this PC" }
    # Only a Store Python reachable: build.ps1 stops in plain words instead of "Access denied"
    $env:ProgramFiles = Join-Path $fake "Program Files"
    Set-Content -LiteralPath (Join-Path $storeDir "python.exe") "x"
    $env:PATH = $storeDir + ";" + (Join-Path $env:SystemRoot "System32")
    $msg = ""; try { [void](Resolve-BuildPython "") } catch { $msg = "$_" }
    Check ($msg -match "only Python found is the Microsoft Store's" -and $msg -match "python.org") "only the Store Python on PATH: build.ps1 says so and how to fix it"
    $env:PATH = (Join-Path $fake "only") + ";" + (Join-Path $env:SystemRoot "System32")
    Check ((Resolve-BuildPython "") -eq "python") "no Python at all on PATH: 'python' as before (a build by hand)"
    if ($real) {
        $env:PATH = $savePath
        Use-Python $real
        Check ($env:TF_PYTHON -eq $real) "Use-Python hands the chosen exe to build.ps1 (TF_PYTHON)"
    }
} finally {
    $env:PATH = $savePath; $env:ProgramFiles = $savePF; $env:TF_PYTHON = $saveTF
    Remove-Item -LiteralPath $fake -Recurse -Force -ErrorAction SilentlyContinue
}

if ($failed) { Write-Host "`n$failed check(s) failed" -ForegroundColor Red; exit 1 }
Write-Host "`nall checks passed" -ForegroundColor Green
exit 0
