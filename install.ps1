<#
.SYNOPSIS
    cloudctl installer for Windows.

.DESCRIPTION
    Downloads the release archive matching this machine's architecture,
    verifies it against SHA256SUMS, and installs cloudctl.exe.

        irm https://raw.githubusercontent.com/uchiha-vivek/cloudctl/main/install.ps1 | iex

.PARAMETER Version
    Version to install, e.g. 0.1.0. Defaults to the latest release.
    Also read from $env:CLOUDCTL_VERSION.

.PARAMETER InstallDir
    Install directory. Defaults to $env:LOCALAPPDATA\Programs\cloudctl.
    Also read from $env:CLOUDCTL_INSTALL_DIR.
#>
[CmdletBinding()]
param(
    [string]$Version    = $env:CLOUDCTL_VERSION,
    [string]$InstallDir = $env:CLOUDCTL_INSTALL_DIR
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$Repo = 'uchiha-vivek/cloudctl'
$Bin  = 'cloudctl'

# Windows PowerShell 5.1 negotiates TLS 1.0 by default, which GitHub refuses.
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

# --- target triple -----------------------------------------------------------
$arch = switch ($env:PROCESSOR_ARCHITECTURE) {
    'AMD64' { 'x86_64' }
    'ARM64' { 'aarch64' }
    'x86'   { throw '32-bit Windows is not supported.' }
    default { throw "Unsupported architecture: $($env:PROCESSOR_ARCHITECTURE)" }
}
$target = "$arch-pc-windows-msvc"

# --- version -----------------------------------------------------------------
if ([string]::IsNullOrWhiteSpace($Version)) {
    Write-Host 'Resolving latest release...'
    $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" `
                             -Headers @{ 'User-Agent' = 'cloudctl-installer' }
    $Version = $rel.tag_name
}
$Version = $Version -replace '^v', ''

if ([string]::IsNullOrWhiteSpace($InstallDir)) {
    $InstallDir = Join-Path $env:LOCALAPPDATA 'Programs\cloudctl'
}

# --- download ----------------------------------------------------------------
$stage = "$Bin-v$Version-$target"
$asset = "$stage.zip"
$base  = "https://github.com/$Repo/releases/download/v$Version"
$tmp   = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Path $tmp -Force | Out-Null

try {
    Write-Host "Downloading $Bin v$Version for $target..."
    $zip = Join-Path $tmp $asset
    try {
        Invoke-WebRequest -Uri "$base/$asset" -OutFile $zip -UseBasicParsing
    } catch {
        throw "No release asset $asset. Check that v$Version publishes a build for $target."
    }

    # --- verify --------------------------------------------------------------
    try {
        $sumsPath = Join-Path $tmp 'SHA256SUMS'
        Invoke-WebRequest -Uri "$base/SHA256SUMS" -OutFile $sumsPath -UseBasicParsing
        $line = Get-Content $sumsPath | Where-Object { $_ -match [regex]::Escape($asset) } | Select-Object -First 1
        if ($line) {
            $expected = ($line -split '\s+')[0]
            $actual   = (Get-FileHash -Path $zip -Algorithm SHA256).Hash.ToLower()
            if ($actual -ne $expected.ToLower()) {
                throw "Checksum mismatch for $asset (expected $expected, got $actual)."
            }
            Write-Host 'Checksum verified.'
        }
    } catch [System.Net.WebException] {
        Write-Warning 'SHA256SUMS unavailable; skipping checksum verification.'
    }

    # --- install -------------------------------------------------------------
    Expand-Archive -Path $zip -DestinationPath $tmp -Force
    $exe = Join-Path $tmp "$stage\$Bin.exe"
    if (-not (Test-Path $exe)) { throw "Archive did not contain $Bin.exe." }

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    # A running cloudctl.exe holds a lock on the file; a clear message beats
    # PowerShell's generic "being used by another process".
    try {
        Copy-Item -Path $exe -Destination (Join-Path $InstallDir "$Bin.exe") -Force
    } catch [System.IO.IOException] {
        throw "Could not replace $InstallDir\$Bin.exe - close any running $Bin process and retry."
    }

    Write-Host "Installed $Bin v$Version to $InstallDir\$Bin.exe"

    # --- PATH ----------------------------------------------------------------
    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    if ($userPath -notlike "*$InstallDir*") {
        $newPath = if ([string]::IsNullOrEmpty($userPath)) { $InstallDir } else { "$userPath;$InstallDir" }
        [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
        # The User-scope change does not reach this already-running shell.
        $env:Path = "$env:Path;$InstallDir"
        Write-Host "Added $InstallDir to your user PATH. Open a new terminal for it to take effect elsewhere."
    }

    & (Join-Path $InstallDir "$Bin.exe") version
}
finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
