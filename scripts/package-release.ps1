param(
    [string]$Version = "0.1.0",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

if (-not $SkipBuild) {
    Write-Host "Building release binary..." -ForegroundColor Cyan
    cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release failed."
    }
}

$ExePath = Join-Path $Root "target\release\ttl-advance.exe"
if (-not (Test-Path $ExePath)) {
    throw "Release binary not found at $ExePath"
}

$DistDir = Join-Path $Root "dist"
$StageDir = Join-Path $DistDir "ttl-advance"
$ZipPath = Join-Path $DistDir "ttl-advance-v$Version-windows-x86_64.zip"

if (Test-Path $StageDir) { Remove-Item $StageDir -Recurse -Force }
if (Test-Path $ZipPath) { Remove-Item $ZipPath -Force }
New-Item -ItemType Directory -Path $StageDir -Force | Out-Null

# Core executable & MIT docs
Copy-Item $ExePath (Join-Path $StageDir "ttl-advance.exe")
Copy-Item (Join-Path $Root "LICENSE") $StageDir
Copy-Item (Join-Path $Root "README.md") $StageDir

# Runtime folders (zero secrets, zero personal configs)
Copy-Item (Join-Path $Root "overlays") (Join-Path $StageDir "overlays") -Recurse
Copy-Item (Join-Path $Root "extension") (Join-Path $StageDir "extension") -Recurse
Copy-Item (Join-Path $Root "addons") (Join-Path $StageDir "addons") -Recurse

New-Item -ItemType Directory -Path (Join-Path $StageDir "scripts") -Force | Out-Null
Copy-Item (Join-Path $Root "scripts\tiktok_bridge.py") (Join-Path $StageDir "scripts\tiktok_bridge.py")

# Remove generated/browser metadata and Python caches if present
Get-ChildItem -Path $StageDir -Directory -Recurse -Filter "__pycache__" | Remove-Item -Recurse -Force
Get-ChildItem -Path $StageDir -Directory -Recurse -Filter "_metadata" | Remove-Item -Recurse -Force

# Defensive: never ship personal configuration or credentials
foreach ($secret in @("ttl_advance.toml", "spotify_tokens.json", "mod_log.json", "overlay_presets.json")) {
    Get-ChildItem -Path $StageDir -Recurse -File -Filter $secret -ErrorAction SilentlyContinue |
        Remove-Item -Force
}

Compress-Archive -Path $StageDir -DestinationPath $ZipPath -CompressionLevel Optimal
Write-Host "Created portable release zip: $ZipPath" -ForegroundColor Green
