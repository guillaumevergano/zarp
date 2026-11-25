#!/usr/bin/env powershell
#
# Zarp on Windows: builds Zarp in release with its installer (script\windows\bundle.ps1, oss
# channel) and installs it for the current user, by default in %LOCALAPPDATA%\Programs\Zarp, with
# a Start menu shortcut. No code signing and no automatic updates. Run it again after pulling to
# replace the installed copy; a running Zarp is closed first.
#
# The Windows counterpart of script/install_local (macOS). The installer registers what Zarp needs
# from Windows: the zarp:// links, the Explorer "Open Zarp in new tab" entries, and the Start
# menu shortcut whose id lets Zarp's notifications show.
#
# Usage: .\script\windows\install_local.ps1 [-NoOpen] [-SkipBuild]
#   -NoOpen     Install without launching Zarp afterwards.
#   -SkipBuild  Reuse script\windows\Output\ZarpSetup.exe from an earlier build.
#
# Needs the tools script\windows\bootstrap.ps1 installs (Rust, Visual Studio Build Tools, Inno
# Setup, cargo-about, ...).

Param(
    [Switch]$NoOpen,
    [Switch]$SkipBuild,
    [Switch]$Help
)

$ErrorActionPreference = 'Stop'

if ($Help) {
    Get-Content $MyInvocation.MyCommand.Path |
        Select-Object -Skip 2 -First 15 |
        ForEach-Object { $_ -replace '^# ?', '' }
    exit 0
}

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
Set-Location $RepoRoot

$Installer = Join-Path $RepoRoot 'script\windows\Output\ZarpSetup.exe'

# Inno Setup's default location, for when it is not on PATH yet.
if (-not (Get-Command ISCC -ErrorAction SilentlyContinue)) {
    foreach ($dir in @("${env:ProgramFiles(x86)}\Inno Setup 6", "$env:ProgramFiles\Inno Setup 6", "$env:LOCALAPPDATA\Programs\Inno Setup 6")) {
        if (Test-Path (Join-Path $dir 'ISCC.exe')) {
            $env:PATH = "$dir;$env:PATH"
            break
        }
    }
}

if (-not $SkipBuild) {
    Write-Output 'Building Zarp (release) and its installer...'
    & (Join-Path $PSScriptRoot 'bundle.ps1') -CHANNEL oss
    if (-not $?) {
        Write-Error 'The build failed.'
        exit 1
    }
}
if (-not (Test-Path $Installer -PathType Leaf)) {
    Write-Error "$Installer not found; run without -SkipBuild."
    exit 1
}

# Close the installed Zarp, so its files can be replaced.
$Installed = $null
try {
    $Installed = (Get-ItemProperty -Path 'HKCU:\SOFTWARE\guillaumevergano\Zarp' -Name InstallationPath -ErrorAction Stop).InstallationPath
} catch {}
if ($Installed) {
    $Running = Get-Process -Name 'warp-oss' -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -eq $Installed }
    if ($Running) {
        Write-Output 'Closing the installed Zarp...'
        $Running | ForEach-Object { [void]$_.CloseMainWindow() }
        foreach ($i in 1..10) {
            Start-Sleep -Seconds 1
            $Running = $Running | Where-Object { -not $_.HasExited }
            if (-not $Running) { break }
        }
        $Running | Stop-Process -Force -ErrorAction SilentlyContinue
    }
}

Write-Output 'Installing Zarp...'
$Arguments = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER')
if ($NoOpen) {
    $Arguments += '/nolaunch=1'
}
$Process = Start-Process -FilePath $Installer -ArgumentList $Arguments -PassThru -Wait
if ($Process.ExitCode -ne 0) {
    Write-Error "The installer failed (exit code $($Process.ExitCode))."
    exit 1
}

$Installed = (Get-ItemProperty -Path 'HKCU:\SOFTWARE\guillaumevergano\Zarp' -Name InstallationPath).InstallationPath
Write-Output "Installed Zarp at $Installed"
