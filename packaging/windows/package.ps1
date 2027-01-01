<#
.SYNOPSIS
  Build, sign and package SnipeMaterial for Windows.

.DESCRIPTION
  Produces, in $env:DIST (default: dist/release):
    snipematerial-<version>-windows-<arch>.msi            per-machine installer (WiX v5)
    snipematerial-<version>-windows-<arch>-portable.zip   snipematerial.exe + snipematerial-cli.exe + licences

  The binaries link the C runtime statically (+crt-static), so neither the MSI nor the portable
  zip needs the Visual C++ redistributable. Signing is delegated to sign.ps1 (skipped with a
  warning when no signing secrets are set).

  Needs: Rust (MSVC toolchain + the target), the Windows SDK (rc.exe, signtool.exe),
  and WiX v5: dotnet tool install --global wix --version 5.0.2; wix extension add -g WixToolset.UI.wixext/5.0.2

.EXAMPLE
  pwsh packaging/windows/package.ps1 -Arch x64
  pwsh packaging/windows/package.ps1 -Arch x86 -SkipBuild
  pwsh packaging/windows/package.ps1 -Arch arm64     # cross-compiled; needs the MSVC ARM64 build tools
#>
param(
  [ValidateSet('x64', 'x86', 'arm64')] [string] $Arch = 'x64',
  [switch] $SkipBuild,
  # SnipeMaterial Nightly: a GUI-only x86_64 zip, built by nightly.ps1 (never the stable MSI).
  [switch] $Nightly,
  [switch] $BuildOnly
)

$ErrorActionPreference = 'Stop'
if ($BuildOnly -and -not $Nightly) { throw '-BuildOnly is only for secret-free nightly compilation' }

$Root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path

function Invoke-Native([string] $What, [scriptblock] $Block) {
  Write-Output "==> $What"
  & $Block
  if ($LASTEXITCODE -ne 0) { throw "$What failed with exit code $LASTEXITCODE" }
}

# The version lives in one place: [workspace.package] version in the root Cargo.toml.
$Version = $env:SNIPEMATERIAL_VERSION
if (-not $Version) {
  $inWorkspacePackage = $false
  foreach ($line in Get-Content (Join-Path $Root 'Cargo.toml')) {
    if ($line -match '^\s*\[') { $inWorkspacePackage = ($line.Trim() -eq '[workspace.package]'); continue }
    if ($inWorkspacePackage -and $line -match '^\s*version\s*=\s*"([^"]+)"') { $Version = $Matches[1]; break }
  }
}
if (-not $Version) { throw 'could not read [workspace.package] version from Cargo.toml' }

# MSI ProductVersion permits only numeric version components
$MsiVersion = ($Version -split '-')[0]

$Target = switch ($Arch) { 'x64' { 'x86_64-pc-windows-msvc' } 'x86' { 'i686-pc-windows-msvc' } 'arm64' { 'aarch64-pc-windows-msvc' } }
$Dist = if ($env:DIST) { $env:DIST } else { Join-Path $Root 'dist\release' }
$TargetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $Root 'target' }
New-Item -ItemType Directory -Force -Path $Dist | Out-Null

# Nightly requires the prepared commit and original run date
if (-not $Nightly) {
  if (-not $env:SNIPEMATERIAL_BUILD_SHA) { $env:SNIPEMATERIAL_BUILD_SHA = (git -C $Root rev-parse HEAD 2>$null) }
  if (-not $env:SNIPEMATERIAL_BUILD_DATE) { $env:SNIPEMATERIAL_BUILD_DATE = (Get-Date).ToUniversalTime().ToString('yyyy-MM-dd') }
}

Write-Output "SnipeMaterial $Version for Windows $Arch ($Target)"

if ($Nightly) {
  & (Join-Path $PSScriptRoot 'nightly.ps1') -Arch $Arch -Version $Version -Target $Target -TargetDir $TargetDir -Dist $Dist -SkipBuild:$SkipBuild -BuildOnly:$BuildOnly
  return
}

if (-not $SkipBuild) {
  $env:SNIPEMATERIAL_BUILD_CHANNEL = 'stable'

  # Static CRT: no VC++ redistributable needed. Scoped to the target so host build scripts and
  # proc-macros are unaffected.
  $flagVar = 'CARGO_TARGET_' + ($Target.ToUpper() -replace '-', '_') + '_RUSTFLAGS'
  [Environment]::SetEnvironmentVariable($flagVar, '-C target-feature=+crt-static')
  # Fail the build (rather than warn) if the icon/VERSIONINFO can't be embedded.
  $env:SNIPEMATERIAL_REQUIRE_WINRES = '1'
  Invoke-Native "cargo build ($Target)" { cargo build --release --locked -p snipematerial -p snipematerial-cli --target $Target }
}

$Bin = Join-Path $TargetDir "$Target\release"

# Match the COFF machine field to the requested package architecture
# The optional header distinguishes the GUI app from the CLI that needs a console
function Get-PeHeader([string] $Path) {
  $stream = [IO.File]::OpenRead($Path)
  try {
    $reader = [IO.BinaryReader]::new($stream)

    # The DOS header stores the offset to the PE signature at 0x3C
    $stream.Position = 0x3C
    $headerOffset = $reader.ReadInt32()

    # Machine follows the four-byte signature and Subsystem is at PE offset 0x5C in both formats
    $stream.Position = $headerOffset + 4L
    $machine = $reader.ReadUInt16()
    $stream.Position = $headerOffset + 0x5CL
    $subsystem = $reader.ReadUInt16()

    return @{ Machine = $machine; Subsystem = $subsystem }
  } finally {
    $stream.Dispose()
  }
}

$Machine = switch ($Arch) { 'x64' { 0x8664 } 'x86' { 0x14C } 'arm64' { 0xAA64 } }
foreach ($check in @(@('snipematerial.exe', 2), @('snipematerial-cli.exe', 3))) {
  $h = Get-PeHeader (Join-Path $Bin $check[0])
  if ($h.Machine -ne $Machine) { throw "$($check[0]) is for machine 0x$('{0:X}' -f $h.Machine), expected 0x$('{0:X}' -f $Machine) ($Arch)" }
  if ($h.Subsystem -ne $check[1]) { throw "$($check[0]) has PE subsystem $($h.Subsystem), expected $($check[1])" }
  Write-Output "ok $($check[0]): $Arch, PE subsystem $($h.Subsystem)"
}
if ((Get-Item -LiteralPath (Join-Path $Bin 'snipematerial.exe')).VersionInfo.ProductName -eq 'SnipeMaterial Nightly') {
  throw 'a nightly executable cannot be packaged as stable'
}

$Stage = Join-Path $TargetDir "windows-package\$Arch"
Remove-Item -Recurse -Force $Stage -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $Stage | Out-Null
Copy-Item (Join-Path $Bin 'snipematerial.exe'), (Join-Path $Bin 'snipematerial-cli.exe') $Stage

& (Join-Path $PSScriptRoot 'sign.ps1') (Join-Path $Stage 'snipematerial.exe') (Join-Path $Stage 'snipematerial-cli.exe')

# Stage documentation once so the MSI and portable ZIP carry the same notices and licences
$DocumentationDirectory = Join-Path $Stage 'docs'
New-Item -ItemType Directory -Force -Path $DocumentationDirectory | Out-Null
foreach ($DocumentationFile in 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE', 'ATTRIBUTION.md') {
  Copy-Item -LiteralPath (Join-Path $Root $DocumentationFile) -Destination $DocumentationDirectory
}

# Include craft-fonts notices for both the UI faces and the SBS fallback font
if ($env:CRAFT_FONTS_DIR) {
  foreach ($FontNotice in Get-ChildItem -Path (Join-Path $env:CRAFT_FONTS_DIR 'fonts\*\OFL.txt') -File -ErrorAction SilentlyContinue) {
    Copy-Item -LiteralPath $FontNotice.FullName -Destination (Join-Path $DocumentationDirectory "OFL-$($FontNotice.Directory.Name).txt")
  }
}

# ---- MSI ---------------------------------------------------------------------------------------
$Msi = Join-Path $Dist "snipematerial-$Version-windows-$Arch.msi"
Invoke-Native 'WiX UI extension' { wix extension add -g WixToolset.UI.wixext/5.0.2 }
Invoke-Native 'wix build' {
  wix build (Join-Path $PSScriptRoot 'snipematerial.wxs') -arch $Arch -ext WixToolset.UI.wixext `
    -d "Version=$MsiVersion" -d "BinDir=$Stage" -d "IconPath=$(Join-Path $Root 'assets\app-icon\snipematerial.ico')" `
    -d "DocsDir=$DocumentationDirectory" -o $Msi
}
Invoke-Native 'MSI shortcut icon validation (ICE50)' {
  wix msi validate $Msi -ice ICE50 -intermediateFolder (Join-Path $Stage 'msi-validation')
}

# Only sign an MSI that passes the compiled policy checks
& (Join-Path $PSScriptRoot 'check-install-policy.ps1') -MsiPath $Msi

# Keep WiX debug symbols out of release assets
Remove-Item -Force -ErrorAction SilentlyContinue ([IO.Path]::ChangeExtension($Msi, '.wixpdb'))
& (Join-Path $PSScriptRoot 'sign.ps1') $Msi

# ---- portable zip ------------------------------------------------------------------------------
$Portable = Join-Path $TargetDir "windows-package\snipematerial-$Version-windows-$Arch-portable"
Remove-Item -Recurse -Force $Portable -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $Portable | Out-Null
Copy-Item (Join-Path $Stage '*.exe') $Portable
Copy-Item -Recurse (Join-Path $DocumentationDirectory '*') $Portable
$Zip = Join-Path $Dist "snipematerial-$Version-windows-$Arch-portable.zip"
Remove-Item -Force $Zip -ErrorAction SilentlyContinue
Add-Type -AssemblyName System.IO.Compression -ErrorAction Stop
Add-Type -AssemblyName System.IO.Compression.FileSystem -ErrorAction Stop
$zipStream = [IO.File]::Open($Zip, 'Create')
$zipArchive = New-Object IO.Compression.ZipArchive($zipStream, 'Create')
try {
  $zipBase = (Get-Item $Portable).Parent.FullName + [IO.Path]::DirectorySeparatorChar
  Get-ChildItem -Recurse -File $Portable | ForEach-Object {
    $zipEntryName = $_.FullName.Substring($zipBase.Length).Replace([IO.Path]::DirectorySeparatorChar, '/')
    [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zipArchive, $_.FullName, $zipEntryName) | Out-Null
  }
} finally {
  $zipArchive.Dispose()
  $zipStream.Dispose()
}

# The native ARM64 workflow runs the CLI when this host can only cross-compile it
$HostArch = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString().ToLowerInvariant()
if ($Arch -ne 'arm64' -or $HostArch -eq 'arm64') {
  Invoke-Native 'snipematerial-cli --version' { & (Join-Path $Stage 'snipematerial-cli.exe') --version }
} else {
  Write-Output "skipping snipematerial-cli --version: an $Arch build doesn't run on this $HostArch machine"
}

Get-Item $Msi, $Zip | Format-Table Name, Length
