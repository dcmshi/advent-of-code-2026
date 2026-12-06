<#
.SYNOPSIS
    Creates src/bin/dayXX.rs from the template and downloads that day's input.

.DESCRIPTION
    The input is only downloaded if the AOC_SESSION environment variable holds
    your adventofcode.com session cookie (browser dev tools > Application >
    Cookies > "session"). Inputs go in inputs/, which git ignores: the puzzle
    author asks that inputs not be shared publicly.

.EXAMPLE
    ./scripts/new-day.ps1 3
#>
param(
    [Parameter(Mandatory)]
    [ValidateRange(1, 25)]
    [int]$Day
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$dd = '{0:D2}' -f $Day

$src = Join-Path $root "src/bin/day$dd.rs"
if (Test-Path $src) {
    Write-Host "src/bin/day$dd.rs already exists, leaving it alone"
} else {
    $template = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'template.rs'))
    [IO.File]::WriteAllText($src, $template.Replace('{{DAY}}', "$Day"))
    Write-Host "Created src/bin/day$dd.rs"
}

$inputPath = Join-Path $root "inputs/day$dd.txt"
if (Test-Path $inputPath) {
    Write-Host "inputs/day$dd.txt already exists"
} elseif ($env:AOC_SESSION) {
    # The site asks automated tools to identify themselves; point it at this repo.
    $repo = git -C $root remote get-url origin 2>$null
    Invoke-WebRequest -Uri "https://adventofcode.com/2026/day/$Day/input" `
        -Headers @{ Cookie = "session=$env:AOC_SESSION" } `
        -UserAgent "aoc-input-fetcher ($repo)" `
        -OutFile $inputPath
    Write-Host "Downloaded inputs/day$dd.txt"
} else {
    Write-Host "AOC_SESSION isn't set: paste your input into inputs/day$dd.txt"
}
