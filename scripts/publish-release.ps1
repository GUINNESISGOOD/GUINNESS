#Requires -Version 5.1
<#
.SYNOPSIS
  Bump Guinness to a version, build the zip, and publish a GitHub release.

.DESCRIPTION
  Do not run this until a build has been tested. It rewrites the version,
  runs build-release.ps1, commits, tags vX.Y.Z, pushes, and creates the release
  from RELEASE_NOTES.md. The repository is public; gh uses your existing login.

.PARAMETER Version
  The new version, for example 0.1.2
#>
param(
    [Parameter(Mandatory = $true)]
    [string]$Version
)

$ErrorActionPreference = 'Stop'
if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "Version must look like 0.1.2" }

$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo

function Set-Version([string]$path, [string]$pattern, [string]$replacement) {
    $text = Get-Content -Raw -LiteralPath $path
    $next = [regex]::Replace($text, $pattern, $replacement, 1)
    if ($next -eq $text) { throw "Could not update the version in $path" }
    Set-Content -LiteralPath $path -Value $next -NoNewline
}

Set-Version 'Cargo.toml' '(?m)^version = "\d+\.\d+\.\d+"' "version = `"$Version`""
Set-Version 'launcher\src-tauri\Cargo.toml' '(?m)^version = "\d+\.\d+\.\d+"' "version = `"$Version`""
Set-Version 'launcher\package.json' '"version": "\d+\.\d+\.\d+"' "`"version`": `"$Version`""
Set-Version 'launcher\src-tauri\tauri.conf.json' '"version": "\d+\.\d+\.\d+"' "`"version`": `"$Version`""
Set-Version 'launcher\src-tauri\tauri.conf.json' 'Guinness Launcher v\d+\.\d+\.\d+' "Guinness Launcher v$Version"

$notes = Get-Content -Raw -LiteralPath 'RELEASE_NOTES.md'
$changelog = Get-Content -Raw -LiteralPath 'CHANGELOG.md'
if ($changelog -notmatch "(?m)^## $([regex]::Escape($Version))") {
    $changelog = $changelog -replace '(?m)^# Guinness Launcher\r?\n', "# Guinness Launcher`r`n`r`n## $Version`r`n`r`n- See RELEASE_NOTES.md.`r`n"
    Set-Content -LiteralPath 'CHANGELOG.md' -Value $changelog -NoNewline
}

& (Join-Path $PSScriptRoot 'build-release.ps1')
if ($LASTEXITCODE -ne 0) { throw "build-release.ps1 failed ($LASTEXITCODE)" }

$zip = Join-Path $repo "dist\GuinnessLauncher-v$Version-win64.zip"
$sums = Join-Path $repo 'dist\SHA256SUMS.txt'
if (-not (Test-Path -LiteralPath $zip)) { throw "Missing $zip" }
if (-not (Test-Path -LiteralPath $sums)) { throw "Missing $sums" }

git add -A
git commit -m "Release v$Version."
git tag "v$Version"
git push origin HEAD
git push origin "v$Version"
gh release create "v$Version" $zip $sums --title "v$Version" --notes-file 'RELEASE_NOTES.md'
