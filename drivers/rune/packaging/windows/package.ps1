#!/usr/bin/env pwsh
# SPDX-License-Identifier: AGPL-3.0-or-later

# Builds the Rune desktop app's Windows artifacts: a portable .zip, and an
# NSIS installer when makensis is found. Output: packaging/dist/windows/.
#
# The .exe and sherpa-onnx's DLLs stay together, which the driver's build.rs
# expects (Windows searches beside the executable). RUNE_TARGET may name a
# cargo target triple for a cross build; RUNE_MAKENSIS may name makensis.

$ErrorActionPreference = "Stop"

$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$packaging = Split-Path -Parent $here
$workspace = (Resolve-Path (Join-Path $here "..\..")).Path
$driver = Join-Path $workspace "driver"

Set-Location $workspace

$targetRoot = if ($env:CARGO_TARGET_DIR) {
	if ([System.IO.Path]::IsPathRooted($env:CARGO_TARGET_DIR)) { $env:CARGO_TARGET_DIR }
	else { Join-Path $workspace $env:CARGO_TARGET_DIR }
} else {
	Join-Path $workspace "target"
}
$release = Join-Path $targetRoot "release"
if ($env:RUNE_TARGET) {
	$release = Join-Path $targetRoot "$env:RUNE_TARGET\release"
}

$version = (Select-String -Path (Join-Path $driver "Cargo.toml") -Pattern '^version = "(.+)"$').Matches[0].Groups[1].Value
if (-not $version) { throw "no version in driver/Cargo.toml" }

$out = Join-Path $packaging "dist\windows"
if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory -Path $out | Out-Null

$binary = Join-Path $release "onspot-rune.exe"
if (-not (Test-Path $binary)) {
	$buildArgs = @("build", "--release", "--locked", "-p", "onspot-rune-driver")
	if ($env:RUNE_TARGET) { $buildArgs += @("--target", $env:RUNE_TARGET) }
	cargo @buildArgs
}
if (-not (Test-Path $binary)) { throw "$binary was not built" }

$libraries = @(Get-ChildItem $release -Filter *.dll | Where-Object {
	$_.Name -match 'sherpa|onnxruntime'
})
if ($libraries.Count -eq 0) {
	# A warm Cargo cache can skip the build script that copies these beside
	# the binary; the downloaded prebuilt folder still holds them.
	$prebuilt = Join-Path $targetRoot "sherpa-onnx-prebuilt"
	$libraries = @(Get-ChildItem $prebuilt -Recurse -Filter *.dll -ErrorAction SilentlyContinue |
		Where-Object { $_.Name -match 'sherpa|onnxruntime' })
}
if ($libraries.Count -eq 0) {
	throw "sherpa-onnx's DLLs are not beside $binary"
}

$arch = switch ([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture) {
	"X64" { "x86_64" }
	"Arm64" { "aarch64" }
	default { $_.ToString().ToLowerInvariant() }
}

$stage = Join-Path $out "app"
New-Item -ItemType Directory -Path $stage | Out-Null
Copy-Item $binary $stage
$libraries | Copy-Item -Destination $stage
Copy-Item (Join-Path $workspace "..\..\LICENSE") (Join-Path $stage "LICENSE")

$zip = Join-Path $out "onspot-rune_${version}_${arch}.zip"
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip -Force
Remove-Item -Recurse -Force $stage

# NSIS may be on PATH, named, or in its usual per-machine install folder.
$makensis = $env:RUNE_MAKENSIS
if (-not $makensis -and $env:MAKENSIS) { $makensis = $env:MAKENSIS }
if (-not $makensis) {
	$found = Get-Command makensis.exe -ErrorAction SilentlyContinue
	if ($found) { $makensis = $found.Source }
}
if (-not $makensis) {
	$candidates = @(
		(Join-Path ([Environment]::GetFolderPath("ProgramFilesX86")) "NSIS\makensis.exe"),
		(Join-Path ([Environment]::GetFolderPath("ProgramFiles")) "NSIS\makensis.exe")
	)
	$makensis = $candidates | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
}

if ($makensis) {
	$dllFiles = $libraries | ForEach-Object { 'File "' + $_.FullName + '"' }
	$script = @'
Unicode true
Name "onspot"
OutFile "__OUT__"
InstallDir "$LOCALAPPDATA\Programs\onspot-rune"
RequestExecutionLevel user
Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section "Install"
	SetOutPath "$INSTDIR"
	File "__BINARY__"
	__DLLS__
	CreateShortcut "$SMPROGRAMS\onspot.lnk" "$INSTDIR\onspot-rune.exe"
	CreateShortcut "$DESKTOP\onspot.lnk" "$INSTDIR\onspot-rune.exe"
	WriteUninstaller "$INSTDIR\uninstall.exe"
	WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\onspot-rune" "DisplayName" "onspot"
	WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\onspot-rune" "DisplayVersion" "__VERSION__"
	WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\onspot-rune" "Publisher" "onspot contributors"
	WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\onspot-rune" "UninstallString" "$INSTDIR\uninstall.exe"
SectionEnd

Section "Uninstall"
	Delete "$INSTDIR\onspot-rune.exe"
	Delete "$INSTDIR\*.dll"
	Delete "$INSTDIR\LICENSE"
	Delete "$INSTDIR\uninstall.exe"
	RMDir "$INSTDIR"
	Delete "$SMPROGRAMS\onspot.lnk"
	Delete "$DESKTOP\onspot.lnk"
	DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\onspot-rune"
SectionEnd
'@

	$setup = Join-Path $out "onspot-rune_${version}_${arch}-setup.exe"
	$script = $script.Replace("__OUT__", $setup)
	$script = $script.Replace("__BINARY__", $binary)
	$script = $script.Replace("__DLLS__", ($dllFiles -join "`r`n"))
	$script = $script.Replace("__VERSION__", $version)
	$nsis = Join-Path $out "onspot.nsi"
	Set-Content -Path $nsis -Value $script -Encoding utf8
	& $makensis $nsis
	Remove-Item $nsis
	if (-not (Test-Path $setup)) { throw "makensis did not write $setup" }
} else {
	Write-Warning "makensis is missing; the .zip is the Windows artifact"
}

Get-ChildItem $out | Format-Table Name, Length
