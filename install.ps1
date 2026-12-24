# Starcord setup for Windows. Run Install.cmd; it passes these options through.
#   -DryRun         show what would change, change nothing (-WhatIf does the same)
#   -Uninstall      remove Starcord only
#   -Rollback       undo the last Starcord setup change
#   -Yes            do not ask before changing Starcord's files and settings
#   -PhoeCordPath   phoecord.exe or its folder, if setup cannot find it
#   -ConfigPath, -PluginsPath   both paths from "phoecord paths", to skip detection
[CmdletBinding()]
param(
    [Alias('WhatIf')][switch]$DryRun, [switch]$Uninstall, [switch]$Rollback, [switch]$Yes,
    [string]$PhoeCordPath, [string]$ConfigPath, [string]$PluginsPath
)
$ErrorActionPreference = 'Stop'
$version = '0.4.0'
$pinned = @{
    'plugin.toml' = '272258faffdba9846e2610b0836669da58c01f14fbfd6099292ad98dfb8ddd22'
    'plugin.wasm' = 'e8d2c2457a4fed95384204d428ae007ff6a0f415f879ecf2a8898762c34c5d77'
}
$releasePage = 'https://github.com/Nanda070/phoecord/releases/latest'
$utf8 = New-Object Text.UTF8Encoding($false, $true)

function Get-Sha256([byte[]]$Bytes) {
    $sha = [Security.Cryptography.SHA256]::Create()
    try { ([BitConverter]::ToString($sha.ComputeHash($Bytes)) -replace '-').ToLowerInvariant() } finally { $sha.Dispose() }
}

# A closed window or an ended input counts as "cancel".
function Read-Answer([string]$Question) {
    Write-Host "$Question " -NoNewline
    $line = [Console]::In.ReadLine()
    if ($null -eq $line) { return 'c' }
    $line.Trim().ToLowerInvariant()
}
function Stop-Cancelled {
    Write-Host 'Cancelled. Starcord changed nothing.'
    exit 2
}

function Find-PhoeCord {
    $places = @()
    if ($PhoeCordPath) { $places += $PhoeCordPath, (Join-Path $PhoeCordPath 'phoecord.exe') }
    else {
        if ($env:LOCALAPPDATA) { $places += Join-Path $env:LOCALAPPDATA 'PhoeCord\phoecord.exe' }
        $key = Get-ItemProperty -LiteralPath 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\PhoeCord' -ErrorAction SilentlyContinue
        if ($key -and $key.InstallLocation) { $places += Join-Path $key.InstallLocation.Trim('"') 'phoecord.exe' }
        $command = Get-Command phoecord.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($command) { $places += $command.Source }
    }
    $places | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
}

# Reads the two paths by their endings, because PhoeCord translates the labels.
function Get-PhoeCordPaths([string]$Cli) {
    $before = [Console]::OutputEncoding
    try { [Console]::OutputEncoding = New-Object Text.UTF8Encoding($false); $lines = @(& $Cli paths); $code = $LASTEXITCODE }
    finally { [Console]::OutputEncoding = $before }
    $found = @{}
    foreach ($pair in ('Config', 'config\.toml'), ('Plugins', 'plugins')) {
        $hits = @($lines | ForEach-Object { if ($_ -match "((?:[A-Za-z]:[\\/]|\\\\).*[\\/]$($pair[1]))\s*$") { $Matches[1] } })
        if ($code -ne 0 -or $hits.Count -ne 1) { throw 'Could not read the folders from "phoecord paths". Pass them yourself with -ConfigPath and -PluginsPath.' }
        $found[$pair[0]] = $hits[0]
    }
    $found
}

# Returns the paths. If PhoeCord is missing, waits while the user installs it, then carries on.
function Resolve-Paths {
    while ($true) {
        $cli = Find-PhoeCord
        if ($cli) {
            $paths = Get-PhoeCordPaths $cli
            if (Test-Path -LiteralPath $paths.Config -PathType Leaf) { return $paths }
            Write-Host "PhoeCord is installed but has no settings file yet ($($paths.Config))."
            Write-Host 'Open PhoeCord once and finish its setup.'
        } else {
            Write-Host 'PhoeCord was not found. Starcord is a plugin for it and does nothing without it.'
            Write-Host "Official download: $releasePage"
            Write-Host 'Choose the file named PhoeCord_<version>_x64-setup.exe.'
            Write-Host 'PhoeCord is a third-party mod loader. Its setup can change proxy and certificate settings, and'
            Write-Host "client mods may break Discord's terms. Those choices are yours; Starcord does not make them."
        }
        if ($Uninstall -or $Rollback) { throw 'Pass -PhoeCordPath, or both -ConfigPath and -PluginsPath.' }
        if ($DryRun) { Write-Host "`nDry run: setup would wait here for PhoeCord. Nothing was changed."; exit 0 }
        if ($cli) { $answer = Read-Answer "`nPress Enter to check again, or C to cancel:" }
        else { $answer = Read-Answer "`nType O to open the download page, C to cancel, or press Enter once PhoeCord is set up:" }
        if ($answer -in 'c', 'n', 'q') { Stop-Cancelled }
        if ($answer -eq 'o' -and !$cli) {
            try { Start-Process -FilePath $releasePage } catch { Write-Host 'The page could not be opened. Copy the address above into your browser.' }
        }
        Write-Host ''
    }
}

function Stop-Unclear([string]$Why) { throw "$Why Setup will not guess. Edit config.toml by hand as README.md shows." }

# Finds [plugins.<id>] and its enabled key. Any other way of writing it is refused.
function Get-PluginSection([string]$Text, [string]$Id) {
    if ($Text.Contains('"""') -or $Text.Contains("'''")) { Stop-Unclear 'config.toml has multi-line strings.' }
    if ($Text -match '(?m)^[ \t]*(?:["'']?plugins["'']?[ \t]*=|\[\[[ \t]*["'']?plugins)') { Stop-Unclear 'config.toml has an unusual plugins table.' }
    $heading = "^[ \t]*\[plugins\.$Id\][ \t]*(?:#.*)?$"
    $start = -1; $end = -1; $count = 0; $position = 0; $inside = $false; $keys = @()
    foreach ($raw in [regex]::Split($Text, '(?<=\n)')) {
        $line = $raw.TrimEnd("`r", "`n")
        if ($line -cmatch $heading) { $count++; $inside = $true; $start = $position; $end = $position + $raw.Length }
        elseif ($line -match '^[ \t]*(#|$)') { }
        elseif ($line -cmatch "\b$Id\b") { Stop-Unclear "config.toml mentions $Id in an unexpected place." }
        elseif ($line -match '^[ \t]*\[') { $inside = $false }
        elseif ($inside) {
            $end = $position + $raw.Length
            if ($line -match '^[ \t]*["'']?enabled\b') {
                if ($line -cnotmatch '^([ \t]*enabled[ \t]*=[ \t]*)(true|false)[ \t]*(?:#.*)?$') { Stop-Unclear "The enabled key of $Id is unusual." }
                $keys += [pscustomobject]@{ At = $position + $Matches[1].Length; Value = $Matches[2] }
            }
        }
        $position += $raw.Length
    }
    if ($count -gt 1 -or $keys.Count -gt 1) { Stop-Unclear "config.toml sets $Id twice." }
    $state = if (!$count) { 'absent' } elseif ($keys.Count -and $keys[0].Value -eq 'true') { 'true' } else { 'false' }
    [pscustomobject]@{ State = $state; Start = $start; End = $end; Key = $(if ($keys.Count) { $keys[0] }) }
}

# Sets a plugin to 'true', 'false' or 'absent' and leaves every other byte alone.
function Set-PluginState([string]$Text, [string]$Id, [string]$State) {
    $section = Get-PluginSection $Text $Id
    if ($section.State -eq $State) { return $Text }
    $nl = if ($Text.Contains("`r`n")) { "`r`n" } else { "`n" }
    if ($State -eq 'absent') {
        $head = $Text.Substring(0, $section.Start)
        if ($head.EndsWith("$nl$nl")) { $head = $head.Substring(0, $head.Length - $nl.Length) }
        return $head + $Text.Substring($section.End)
    }
    if ($section.State -eq 'absent') {
        if ($Text -and !$Text.EndsWith("`n")) { $Text += $nl }
        return "$Text$nl[plugins.$Id]${nl}enabled = $State$nl"
    }
    if ($section.Key) { return $Text.Remove($section.Key.At, $section.Key.Value.Length).Insert($section.Key.At, $State) }
    $head = $Text.Substring(0, $section.End)
    if (!$head.EndsWith("`n")) { $head += $nl }
    "${head}enabled = $State$nl" + $Text.Substring($section.End)
}

function Read-Files([string]$Folder) {
    $files = @{}
    foreach ($name in $pinned.Keys) {
        $path = Join-Path $Folder $name
        if (Test-Path -LiteralPath $path -PathType Leaf) { $files[$name] = [IO.File]::ReadAllBytes($path) }
    }
    $files
}
# Makes the folder hold exactly these versions of the two plugin files; other files stay.
function Write-Files([string]$Folder, [hashtable]$Files) {
    foreach ($name in $pinned.Keys) {
        $path = Join-Path $Folder $name
        if ($Files.ContainsKey($name)) {
            $same = (Test-Path -LiteralPath $path -PathType Leaf) -and (Get-Sha256 ([IO.File]::ReadAllBytes($path))) -eq (Get-Sha256 $Files[$name])
            if (!$same) { [void][IO.Directory]::CreateDirectory($Folder); [IO.File]::WriteAllBytes($path, $Files[$name]) }
        } elseif (Test-Path -LiteralPath $path) { [IO.File]::Delete($path) }
    }
}
function Remove-IfEmpty([string]$Folder) {
    if ((Test-Path -LiteralPath $Folder) -and ![IO.Directory]::GetFileSystemEntries($Folder).Length) { [IO.Directory]::Delete($Folder) }
}
function Write-Config([string]$Path, [byte[]]$Old, [byte[]]$New) {
    $temporary = "$Path.starcord.tmp"
    try {
        [IO.File]::WriteAllBytes($temporary, $New)
        if ((Get-Sha256 ([IO.File]::ReadAllBytes($Path))) -ne (Get-Sha256 $Old)) { throw 'config.toml changed while setup was running. Run setup again.' }
        [IO.File]::Replace($temporary, $Path, [NullString]::Value)
    } finally { [IO.File]::Delete($temporary) }
}

try {
    Write-Host "Starcord by _starweaver_, version $version`n"
    if ($Uninstall -and $Rollback) { throw 'Use -Uninstall or -Rollback, not both.' }
    if ([bool]$ConfigPath -ne [bool]$PluginsPath) { throw 'Pass both -ConfigPath and -PluginsPath, or neither.' }

    $package = @{}
    if (!$Uninstall -and !$Rollback) {
        $package = Read-Files (Join-Path $PSScriptRoot 'starcord')
        foreach ($name in $pinned.Keys) {
            if (!$package.ContainsKey($name)) { throw "starcord\$name is missing. Extract the whole ZIP first." }
            if ((Get-Sha256 $package[$name]) -ne $pinned[$name]) { throw "starcord\$name does not match its checksum. Download Starcord again." }
        }
    }

    $paths = if ($ConfigPath) { @{ Config = $ConfigPath; Plugins = $PluginsPath } } else { Resolve-Paths }
    if (!(Test-Path -LiteralPath $paths.Config -PathType Leaf)) { throw "No settings file at $($paths.Config)." }
    $config = (Get-Item -LiteralPath $paths.Config -Force).FullName
    $plugins = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($paths.Plugins).TrimEnd('\', '/')
    if ((Split-Path $plugins -Leaf) -ne 'plugins' -or !(Test-Path -LiteralPath (Split-Path $plugins -Parent) -PathType Container)) { throw "$plugins is not PhoeCord's plugins folder." }
    $target = Join-Path $plugins 'starcord'
    foreach ($path in $config, $plugins, $target, "$target\plugin.toml", "$target\plugin.wasm") {
        if ((Test-Path -LiteralPath $path) -and ((Get-Item -LiteralPath $path -Force).Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw "$path is a link. Setup only writes to real folders." }
    }

    $oldBytes = [IO.File]::ReadAllBytes($config)
    try { $oldText = $utf8.GetString($oldBytes) } catch { throw 'config.toml is not valid UTF-8.' }
    $oldFiles = Read-Files $target
    $starcord = (Get-PluginSection $oldText 'starcord').State
    $orbitkit = (Get-PluginSection $oldText 'orbitkit').State
    $backups = Join-Path (Split-Path $config -Parent) 'Starcord-backups'
    $source = $null
    $plan = @()

    if ($Rollback) {
        if (Test-Path -LiteralPath $backups) {
            $source = Get-ChildItem -LiteralPath $backups -Directory | Where-Object { $_.Name -notlike '*-restored' } | Sort-Object Name | Select-Object -Last 1
        }
        if (!$source) { throw "No backup to roll back to in $backups." }
        $was = $utf8.GetString([IO.File]::ReadAllBytes((Join-Path $source.FullName 'config.toml')))
        $newFiles = Read-Files $source.FullName
        $newText = Set-PluginState $oldText 'starcord' (Get-PluginSection $was 'starcord').State
        $orbitkitWas = (Get-PluginSection $was 'orbitkit').State
        if ($orbitkit -ne 'absent' -and $orbitkitWas -ne 'absent') { $newText = Set-PluginState $newText 'orbitkit' $orbitkitWas }
        $plan += "Undo the Starcord change saved as $($source.Name)"
        if ($newFiles.Count) { $plan += "Restore the previous Starcord files in $target" } else { $plan += "Remove the Starcord files from $target" }
        $plan += 'Restore the on/off settings of Starcord and OrbitKit; other settings stay as they are now'
    } elseif ($Uninstall) {
        if ($starcord -eq 'absent' -and !$oldFiles.Count) { Write-Host 'Starcord is not installed. Nothing to do.'; exit 0 }
        $newFiles = @{}
        $newText = Set-PluginState $oldText 'starcord' 'absent'
        $plan += "Remove plugin.toml and plugin.wasm from $target"
        $plan += 'Remove [plugins.starcord] from config.toml'
    } else {
        if ($oldFiles.ContainsKey('plugin.toml') -and [Text.Encoding]::UTF8.GetString($oldFiles['plugin.toml']) -match '(?m)^version[ \t]*=[ \t]*"(\d+(?:\.\d+){1,3})"') {
            if ([version]$Matches[1] -gt [version]$version) { throw "Starcord $($Matches[1]) is already installed and is newer than $version. Uninstall it first to go back." }
        }
        $newFiles = $package
        $newText = Set-PluginState $oldText 'starcord' 'true'
        $plan += "Copy plugin.toml and plugin.wasm to $target"
        $plan += 'Turn on [plugins.starcord] in config.toml'
        if ($orbitkit -eq 'true') {
            $newText = Set-PluginState $newText 'orbitkit' 'false'
            $plan += 'Turn off OrbitKit, the old name of this plugin, so that only one of them handles !ok. Its files stay'
        }
        $outdated = @($pinned.Keys | Where-Object { !$oldFiles.ContainsKey($_) -or (Get-Sha256 $oldFiles[$_]) -ne $pinned[$_] })
        if (!$outdated.Count -and $newText -ceq $oldText) { Write-Host "Starcord $version is already installed and turned on. Nothing to do."; exit 0 }
    }

    Write-Host 'This will:'
    $plan | ForEach-Object { Write-Host "  - $_" }
    Write-Host "  - Save a backup in $backups"
    if ($DryRun) { Write-Host "`nDry run: nothing was changed."; exit 0 }
    if (!$Yes -and (Read-Answer "`nContinue? Type Y and press Enter:") -notin 'y', 'yes') { Stop-Cancelled }

    $hadBackups = Test-Path -LiteralPath $backups
    $hadPlugins = Test-Path -LiteralPath $plugins
    $stamp = [DateTime]::Now.ToString('yyyyMMdd-HHmmss-fff', [Globalization.CultureInfo]::InvariantCulture)
    # A backup made by a rollback is kept for safety but is not itself a rollback target.
    if ($Rollback) { $stamp += '-before-rollback-restored' }
    $backup = Join-Path $backups $stamp
    $newBytes = $utf8.GetBytes($newText)
    try {
        [void][IO.Directory]::CreateDirectory($backup)
        [IO.File]::WriteAllBytes((Join-Path $backup 'config.toml'), $oldBytes)
        Write-Files $backup $oldFiles
        # Files go in before the plugin is turned on, and come out after it is turned off.
        if ($newFiles.Count) { Write-Files $target $newFiles }
        if ($newText -cne $oldText) { Write-Config $config $oldBytes $newBytes }
        if (!$newFiles.Count) { Write-Files $target $newFiles }
        if ($source) { [IO.Directory]::Move($source.FullName, "$($source.FullName)-restored") }
    } catch {
        $reason = $_.Exception.Message
        try {
            Write-Files $target $oldFiles
            if ($newText -cne $oldText -and (Get-Sha256 ([IO.File]::ReadAllBytes($config))) -eq (Get-Sha256 $newBytes)) { Write-Config $config $newBytes $oldBytes }
            if (!$oldFiles.Count) { Remove-IfEmpty $target }
            if (!$hadPlugins) { Remove-IfEmpty $plugins }
            if (Test-Path -LiteralPath $backup) { [IO.Directory]::Delete($backup, $true) }
            if (!$hadBackups) { Remove-IfEmpty $backups }
        } catch { throw "$reason`nUndoing it also failed: $($_.Exception.Message)`nYour backup is in $backup" }
        throw "$reason`nNothing was changed. Close Discord and PhoeCord, then try again."
    }
    Remove-IfEmpty $target

    Write-Host "`nDone. Backup: $backup"
    if ($Uninstall) { Write-Host 'Starcord is removed. PhoeCord and your other plugins were not touched.' }
    elseif ($Rollback) { Write-Host 'The last Starcord change is undone.' }
    else {
        Write-Host 'Start Discord Phoenix through PhoeCord. If it is already open, restart it.'
        Write-Host 'Try it in a private channel: !ok bold hello'
        Write-Host 'Results are sent as normal messages. A misspelled command is posted as you typed it.'
    }
} catch {
    Write-Host "`nSetup stopped: $($_.Exception.Message)"
    exit 1
}
