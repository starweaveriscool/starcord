# Installer tests. Every case runs in its own throwaway folder and never touches a real PhoeCord setup.
# Run: powershell -NoProfile -ExecutionPolicy RemoteSigned -File tests\installer.tests.ps1
# Optional: -PhoeCordExe <path to a real phoecord.exe> also checks the result with PhoeCord's own CLI.
param([string]$PhoeCordExe, [string]$Package = (Split-Path $PSScriptRoot -Parent), [string]$Only = '*')
$ErrorActionPreference = 'Stop'
$utf8 = New-Object Text.UTF8Encoding($false)
$root = Join-Path ([IO.Path]::GetTempPath()) ('starcord tests ' + [guid]::NewGuid().ToString('N').Substring(0, 8))
[void][IO.Directory]::CreateDirectory($root)
$script:failed = @(); $script:passed = 0; $script:number = 0

# A stand-in for phoecord.exe: prints the same lines as `phoecord paths`, in UTF-8.
$fakeCli = Join-Path $root 'fake-phoecord.exe'
Add-Type -OutputAssembly $fakeCli -OutputType ConsoleApplication -TypeDefinition @'
using System;
class P { static int Main(string[] a) {
  if (a.Length != 1 || a[0] != "paths") return 9;
  var o = Console.OpenStandardOutput();
  string c = Environment.GetEnvironmentVariable("FAKE_CONFIG"), p = Environment.GetEnvironmentVariable("FAKE_PLUGINS");
  var b = new System.Text.UTF8Encoding(false).GetBytes("config    " + c + "\nCA        C:\\x\\ca.pem\nplugins   " + p + "\nPhoenix   C:\\x\\DiscordPhoenix\\app (0.1.0)\nlanguage  en (default)\n");
  o.Write(b, 0, b.Length); return 0; } }
'@

$baseConfig = "# my settings`nlisten = `"127.0.0.1:18463`"`nintercept = [`n    `"discord.com`",`n]`n`n[plugins.clear_urls]`nenabled = true # keep`n`n# about crown`n[plugins.force_owner_crown]`nenabled = false`n"

function New-Fixture([string]$Name = 'data', [string]$Config = $baseConfig, [switch]$NoLoader) {
    $script:number++
    $dir = Join-Path $root "case $script:number"
    $f = [pscustomobject]@{
        Dir = $dir; Release = "$dir\my release"; Local = "$dir\local"; Data = "$dir\$Name"
        Config = "$dir\$Name\config.toml"; Plugins = "$dir\$Name\plugins"; Starcord = "$dir\$Name\plugins\starcord"
        Backups = "$dir\$Name\Starcord-backups"
    }
    foreach ($d in $f.Release, "$($f.Release)\starcord", $f.Local, $f.Data) { [void][IO.Directory]::CreateDirectory($d) }
    foreach ($x in 'Install.cmd', 'install.ps1', 'starcord\plugin.toml', 'starcord\plugin.wasm') { Copy-Item -LiteralPath "$Package\$x" "$($f.Release)\$x" }
    if (!$NoLoader) { Add-Loader $f }
    [IO.File]::WriteAllText($f.Config, $Config, $utf8)
    $f
}
function Add-Loader($f) {
    [void][IO.Directory]::CreateDirectory("$($f.Local)\PhoeCord")
    Copy-Item -LiteralPath $fakeCli "$($f.Local)\PhoeCord\phoecord.exe"
}
function Start-Setup($f, [string]$Arguments, [hashtable]$Environment = @{}) {
    $i = New-Object Diagnostics.ProcessStartInfo
    $i.FileName = $env:ComSpec
    $i.Arguments = '/d /s /c ""' + "$($f.Release)\Install.cmd" + '" ' + $Arguments + '"'
    $i.WorkingDirectory = $env:SystemRoot
    $i.UseShellExecute = $false; $i.CreateNoWindow = $true
    $i.RedirectStandardInput = $true; $i.RedirectStandardOutput = $true; $i.RedirectStandardError = $true
    $i.EnvironmentVariables['LOCALAPPDATA'] = $f.Local
    $i.EnvironmentVariables['PATH'] = "$env:SystemRoot\System32;$env:SystemRoot"
    $i.EnvironmentVariables['FAKE_CONFIG'] = $f.Config
    $i.EnvironmentVariables['FAKE_PLUGINS'] = $f.Plugins
    foreach ($k in $Environment.Keys) { $i.EnvironmentVariables[$k] = $Environment[$k] }
    [Diagnostics.Process]::Start($i)
}
function Complete-Setup($p) {
    $err = $p.StandardError.ReadToEndAsync(); $out = $p.StandardOutput.ReadToEndAsync()
    if (!$p.WaitForExit(60000)) { $p.Kill(); throw 'setup did not finish in 60 seconds' }
    [pscustomobject]@{ Code = $p.ExitCode; Text = $out.Result + $err.Result }
}
function Invoke-Setup($f, [string]$Arguments, [string]$Answer = '', [hashtable]$Environment = @{}) {
    $p = Start-Setup $f $Arguments $Environment
    $p.StandardInput.Write($Answer); $p.StandardInput.Close()
    Complete-Setup $p
}
function Get-Hash([string]$Path) { (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash }
function Get-Tree([string]$Path) {
    (Get-ChildItem -LiteralPath $Path -Recurse -Force | Sort-Object FullName | ForEach-Object {
        if ($_.PSIsContainer) { $_.FullName } else { "$($_.FullName) $(Get-Hash $_.FullName)" } }) -join "`n"
}
function Read-Config($f) { [IO.File]::ReadAllText($f.Config, $utf8) }
function Assert([bool]$Condition, [string]$Message) { if (!$Condition) { throw $Message } }
function Assert-Code($r, [int]$Code) { Assert ($r.Code -eq $Code) "exit $($r.Code), expected $Code. Output:`n$($r.Text)" }
function Assert-Says($r, [string]$Text) { Assert ($r.Text.Contains($Text)) "missing '$Text' in:`n$($r.Text)" }
function Assert-Installed($f) {
    foreach ($x in 'plugin.toml', 'plugin.wasm') { Assert ((Get-Hash "$($f.Starcord)\$x") -eq (Get-Hash "$Package\starcord\$x")) "$x differs" }
    Assert ((Read-Config $f) -match '(?m)^\[plugins\.starcord\]\r?\nenabled = true\r?$') "not enabled:`n$(Read-Config $f)"
}
function Test([string]$Name, [scriptblock]$Body) {
    if ($Name -notlike $Only) { return }
    try { & $Body; $script:passed++; Write-Host "ok    $Name" }
    catch { $script:failed += $Name; Write-Host "FAIL  $Name`n      $($_.Exception.Message)" }
}

Test 'fresh install adds the plugin and keeps every existing setting' {
    $f = New-Fixture; $r = Invoke-Setup $f '' "y`n"
    Assert-Code $r 0; Assert-Says $r 'Starcord by _starweaver_'; Assert-Installed $f
    Assert ((Read-Config $f).StartsWith($baseConfig)) 'existing settings changed'
    Assert (@(Get-ChildItem $f.Backups).Count -eq 1) 'expected one backup'
    Assert ([IO.File]::ReadAllText((Get-ChildItem $f.Backups -Recurse -Filter config.toml).FullName) -eq $baseConfig) 'backup differs'
}
Test 'dry run changes nothing and asks nothing' {
    foreach ($a in '-DryRun', '-WhatIf') {
        $f = New-Fixture; $before = Get-Tree $f.Dir; $r = Invoke-Setup $f $a
        Assert-Code $r 0; Assert-Says $r 'Dry run'; Assert ((Get-Tree $f.Dir) -eq $before) 'files changed'
    }
}
Test 'answering no or closing the window changes nothing' {
    foreach ($a in "n`n", "`n", '') {
        $f = New-Fixture; $before = Get-Tree $f.Dir; $r = Invoke-Setup $f '' $a
        Assert-Code $r 2; Assert ((Get-Tree $f.Dir) -eq $before) 'files changed'
    }
}
Test 'missing loader: cancel leaves everything intact' {
    foreach ($a in "c`n", '') {
        $f = New-Fixture -NoLoader; $before = Get-Tree $f.Dir; $r = Invoke-Setup $f '' $a
        Assert-Code $r 2; Assert-Says $r 'https://github.com/Nanda070/phoecord/releases'
        Assert ((Get-Tree $f.Dir) -eq $before) 'files changed'
    }
}
Test 'missing loader: dry run explains and stops' {
    $f = New-Fixture -NoLoader; $r = Invoke-Setup $f '-DryRun'; Assert-Code $r 0; Assert-Says $r 'PhoeCord was not found'
}
Test 'missing loader: setup resumes in the same window once PhoeCord exists' {
    $f = New-Fixture -NoLoader; $p = Start-Setup $f ''
    $p.StandardInput.Write("`n"); $p.StandardInput.Flush()
    Start-Sleep -Seconds 3; Assert (!$p.HasExited) 'setup gave up while PhoeCord was missing'
    Add-Loader $f; $p.StandardInput.Write("`ny`n"); $p.StandardInput.Close()
    $r = Complete-Setup $p; Assert-Code $r 0; Assert-Installed $f
}
Test 'PhoeCord installed but never opened: waits for its config' {
    $f = New-Fixture; [IO.File]::Delete($f.Config); $r = Invoke-Setup $f '' "c`n"
    Assert-Code $r 2; Assert-Says $r 'Open PhoeCord once'
}
Test 'a changed plugin file is refused' {
    foreach ($x in 'plugin.wasm', 'plugin.toml') {
        $f = New-Fixture; [IO.File]::AppendAllText("$($f.Release)\starcord\$x", ' '); $before = Get-Tree $f.Dir
        $r = Invoke-Setup $f '-Yes'; Assert-Code $r 1; Assert-Says $r 'checksum'; Assert ((Get-Tree $f.Dir) -eq $before) 'files changed'
    }
}
Test 'custom paths work without the loader CLI' {
    $f = New-Fixture -Name 'my data & (more)' -NoLoader
    $r = Invoke-Setup $f "-Yes -ConfigPath `"$($f.Config)`" -PluginsPath `"$($f.Plugins)`""; Assert-Code $r 0; Assert-Installed $f
    $r = Invoke-Setup $f "-Yes -ConfigPath `"$($f.Config)`""; Assert-Code $r 1
}
Test 'a loader in another folder is found with -PhoeCordPath' {
    $f = New-Fixture -NoLoader; $d = "$($f.Dir)\other place"; [void][IO.Directory]::CreateDirectory($d); Copy-Item $fakeCli "$d\phoecord.exe"
    $r = Invoke-Setup $f "-Yes -PhoeCordPath `"$d`""; Assert-Code $r 0; Assert-Installed $f
}
Test 'non-English folder names from phoecord paths work' {
    $f = New-Fixture -Name ('J' + [char]0xF6 + 'rg ' + [char]0x416 + [char]0x65E5); $r = Invoke-Setup $f '-Yes'; Assert-Code $r 0; Assert-Installed $f
}
Test 'installing twice changes nothing the second time' {
    $f = New-Fixture; Assert-Code (Invoke-Setup $f '-Yes') 0; $before = Get-Tree $f.Dir
    $r = Invoke-Setup $f ''; Assert-Code $r 0; Assert-Says $r 'already installed'; Assert ((Get-Tree $f.Dir) -eq $before) 'files changed'
}
Test 'migration turns OrbitKit off in the same step and rollback turns it on again' {
    $old = $baseConfig + "`n[plugins.orbitkit]`nenabled = true`n"
    $f = New-Fixture -Config $old; $k = "$($f.Plugins)\orbitkit"; [void][IO.Directory]::CreateDirectory($k)
    foreach ($x in 'plugin.toml', 'plugin.wasm') { [IO.File]::WriteAllText("$k\$x", "old $x") }
    $kept = Get-Tree $k; $r = Invoke-Setup $f '' "y`n"
    Assert-Code $r 0; Assert-Says $r 'OrbitKit'; Assert-Installed $f
    Assert ((Read-Config $f) -match '(?m)^\[plugins\.orbitkit\]\nenabled = false$') 'OrbitKit still on'
    Assert ((Get-Tree $k) -eq $kept) 'OrbitKit files changed'
    $r = Invoke-Setup $f '-Rollback -Yes'; Assert-Code $r 0
    Assert ((Read-Config $f) -ceq $old) "config not restored:`n$(Read-Config $f)"; Assert (!(Test-Path $f.Starcord)) 'Starcord files left'
}
Test 'update replaces the old version and rollback brings it back' {
    $f = New-Fixture -Config ($baseConfig + "`n[plugins.starcord]`nenabled = true`n"); [void][IO.Directory]::CreateDirectory($f.Starcord)
    [IO.File]::WriteAllText("$($f.Starcord)\plugin.toml", "id = `"starcord`"`nversion = `"0.1.0`"`n"); [IO.File]::WriteAllText("$($f.Starcord)\plugin.wasm", 'old')
    $before = Get-Tree $f.Plugins; $r = Invoke-Setup $f '-Yes'; Assert-Code $r 0; Assert-Installed $f
    $r = Invoke-Setup $f '-Rollback -Yes'; Assert-Code $r 0; Assert ((Get-Tree $f.Plugins) -eq $before) 'old files not restored'
    $r = Invoke-Setup $f '-Rollback -Yes'; Assert-Code $r 1; Assert-Says $r 'No backup'
}
Test 'rollback keeps settings changed after the install' {
    $f = New-Fixture; Assert-Code (Invoke-Setup $f '-Yes') 0
    [IO.File]::WriteAllText($f.Config, (Read-Config $f).Replace('enabled = false', 'enabled = true') + "`n[plugins.later]`nenabled = true`n", $utf8)
    Assert-Code (Invoke-Setup $f '-Rollback -Yes') 0; $c = Read-Config $f
    Assert ($c.Contains('[plugins.later]') -and !$c.Contains('starcord') -and !$c.Contains('enabled = false')) $c
}
Test 'an install over a newer version is refused' {
    $f = New-Fixture; [void][IO.Directory]::CreateDirectory($f.Starcord)
    [IO.File]::WriteAllText("$($f.Starcord)\plugin.toml", "id = `"starcord`"`nversion = `"99.0.0`"`n"); $before = Get-Tree $f.Dir
    $r = Invoke-Setup $f '-Yes'; Assert-Code $r 1; Assert-Says $r '99.0.0'; Assert ((Get-Tree $f.Dir) -eq $before) 'files changed'
}
Test 'uninstall removes only Starcord and can be rolled back' {
    foreach ($nl in "`n", "`r`n") {
        $start = $baseConfig.Replace("`n", $nl); $f = New-Fixture -Config $start; Assert-Code (Invoke-Setup $f '-Yes') 0
        [void][IO.Directory]::CreateDirectory("$($f.Plugins)\other"); [IO.File]::WriteAllText("$($f.Plugins)\other\plugin.toml", 'x')
        [IO.File]::WriteAllText("$($f.Starcord)\my notes.txt", 'mine')
        $r = Invoke-Setup $f '-Uninstall' "y`n"; Assert-Code $r 0
        Assert ((Read-Config $f) -ceq $start) "config differs:`n$(Read-Config $f)"
        Assert ((Get-ChildItem $f.Starcord).Name -eq 'my notes.txt') 'wrong files left'; Assert (Test-Path "$($f.Plugins)\other\plugin.toml") 'other plugin removed'
        Assert (Test-Path "$($f.Local)\PhoeCord\phoecord.exe") 'loader removed'
        $r = Invoke-Setup $f '-Uninstall'; Assert-Code $r 0; Assert-Says $r 'not installed'
        Assert-Code (Invoke-Setup $f '-Rollback -Yes') 0; Assert-Installed $f
    }
}
Test 'a comment after the Starcord section survives uninstall' {
    $f = New-Fixture -Config "[plugins.starcord]`nenabled = true`n`n# about later`n[plugins.later]`nenabled = true`n"
    Assert-Code (Invoke-Setup $f '-Uninstall -Yes') 0; Assert ((Read-Config $f).Contains("# about later`n[plugins.later]")) (Read-Config $f)
}
Test 'a failed change is undone' {
    $f = New-Fixture; $before = Get-Tree $f.Data; $lock = [IO.File]::Open($f.Config, 'Open', 'Read', 'Read')
    try { $r = Invoke-Setup $f '-Yes' } finally { $lock.Dispose() }
    Assert-Code $r 1; Assert-Says $r 'Nothing was changed'; Assert ((Get-Tree $f.Data) -eq $before) "left behind:`n$(Get-Tree $f.Data)"
    $f = New-Fixture; Assert-Code (Invoke-Setup $f '-Yes') 0; $before = Get-Tree $f.Data
    $lock = [IO.File]::Open("$($f.Starcord)\plugin.wasm", 'Open', 'Read', 'Read')
    try { $r = Invoke-Setup $f '-Uninstall -Yes' } finally { $lock.Dispose() }
    Assert-Code $r 1; Assert ((Get-Tree $f.Data) -eq $before) 'uninstall left a half-removed plugin'
}
Test 'unclear settings are refused without changes' {
    foreach ($c in "[plugins.starcord]`n[plugins.starcord]`n", "[plugins]`nstarcord = { enabled = true }`n", "plugins.starcord.enabled = true`n",
        "[plugins.`"starcord`"]`nenabled = true`n", "plugins_off = [`"orbitkit`"]`n[plugins.orbitkit]`nenabled = false`n", "a = `"`"`"`nx`n`"`"`"`n",
        "[plugins.starcord]`nenabled = `"yes`"`n", "[plugins.starcord]`nenabled = true`nenabled = false`n", "plugins = {}`n", "[[plugins]]`na = 1`n", "[ plugins . orbitkit ]`nenabled = true`n") {
        $f = New-Fixture -Config $c; $before = Get-Tree $f.Dir; $r = Invoke-Setup $f '-Yes'
        Assert-Code $r 1; Assert-Says $r 'by hand'; Assert ((Get-Tree $f.Dir) -eq $before) "files changed for:`n$c"
    }
}
Test 'a linked plugin folder is refused' {
    $f = New-Fixture; $t = "$($f.Dir)\target"; [void][IO.Directory]::CreateDirectory($t); [void][IO.Directory]::CreateDirectory($f.Plugins)
    [void](New-Item -ItemType Junction -Path $f.Starcord -Value $t); $r = Invoke-Setup $f '-Yes'
    $left = @(Get-ChildItem $t).Count; [IO.Directory]::Delete($f.Starcord)
    Assert-Code $r 1; Assert-Says $r 'link'; Assert ($left -eq 0) 'wrote through the link'
}
Test 'a ZIP still blocked by Windows gets instructions, not a bypass' {
    $f = New-Fixture; Set-Content -LiteralPath "$($f.Release)\install.ps1" -Stream Zone.Identifier -Value "[ZoneTransfer]`r`nZoneId=3"
    $r = Invoke-Setup $f '-Yes'; Assert-Code $r 3; Assert-Says $r 'Unblock'; Assert (!(Test-Path $f.Starcord)) 'installed anyway'
    Assert (![IO.File]::ReadAllText("$Package\Install.cmd").Contains('Bypass')) 'launcher bypasses the execution policy'
}
Test 'setup works when started from PowerShell 7' {
    $f = New-Fixture; $r = Invoke-Setup $f '-Yes' '' @{ PSModulePath = 'C:\Program Files\PowerShell\7\Modules' }; Assert-Code $r 0; Assert-Installed $f
}
Test 'pinned version and hashes match the package' {
    $s = [IO.File]::ReadAllText("$Package\install.ps1"); $m = [IO.File]::ReadAllText("$Package\starcord\plugin.toml")
    foreach ($x in 'plugin.toml', 'plugin.wasm') { Assert ($s.Contains((Get-Hash "$Package\starcord\$x").ToLower())) "$x hash not pinned" }
    Assert ($m -match '(?m)^version = "([0-9.]+)"') 'no version'; Assert ($s.Contains("'$($Matches[1])'")) 'version not pinned'
}

Test 'setup never downloads or runs another program itself' {
    $s = [IO.File]::ReadAllText("$Package\install.ps1")
    foreach ($x in 'WebRequest', 'RestMethod', 'WebClient', 'BitsTransfer', 'Expression', 'RunAs') { Assert (!$s.Contains($x)) "found $x" }
}

if ($PhoeCordExe) {
    Test 'real PhoeCord CLI: its paths, its config rewrite and its remove work with setup' {
        $f = New-Fixture -NoLoader -Config ($baseConfig + "`n[plugins.orbitkit]`nenabled = true`n")
        $e = @{ PHOECORD_CONFIG = $f.Config; PHOECORD_DATA = $f.Data }
        foreach ($k in $e.Keys) { [Environment]::SetEnvironmentVariable($k, $e[$k]) }
        try {
            $setup = "-Yes -PhoeCordPath `"$PhoeCordExe`""
            Assert-Code (Invoke-Setup $f $setup '' $e) 0; Assert-Installed $f
            $list = (& $PhoeCordExe plugins) -join "`n"
            Assert ($LASTEXITCODE -eq 0 -and $list -match '(?m)^on +clear_urls') "PhoeCord cannot read the config:`n$list"
            & $PhoeCordExe disable clear_urls | Out-Null; Assert ($LASTEXITCODE -eq 0) 'disable failed'
            $c = Read-Config $f; Assert (!$c.Contains('# my settings')) 'PhoeCord did not rewrite the file'
            Assert ($c -match '\[plugins\.starcord\]\r?\nenabled = true') "PhoeCord lost the setting:`n$c"
            & $PhoeCordExe remove starcord | Out-Null; Assert ($LASTEXITCODE -eq 0) 'PhoeCord does not see Starcord as an installed package'
            Assert (!(Test-Path "$($f.Starcord)\plugin.wasm")) 'PhoeCord did not remove it'
            Assert-Code (Invoke-Setup $f $setup '' $e) 0; Assert-Installed $f
            Assert ((Read-Config $f) -match '\[plugins\.orbitkit\]\r?\nenabled = false') 'OrbitKit is on'
            Assert-Code (Invoke-Setup $f "-Uninstall $setup" '' $e) 0
            Assert (!(Read-Config $f).Contains('starcord') -and !(Test-Path $f.Starcord)) 'left behind'
            & $PhoeCordExe plugins | Out-Null; Assert ($LASTEXITCODE -eq 0) 'config broken after uninstall'
        } finally { foreach ($k in $e.Keys) { [Environment]::SetEnvironmentVariable($k, $null) } }
    }
}
[IO.Directory]::Delete($root, $true)
Write-Host "$script:passed passed, $($script:failed.Count) failed"
exit [int]($script:failed.Count -gt 0)
