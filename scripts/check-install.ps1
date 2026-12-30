# Installs the packed program from a local copy of the website, on Windows.
$ErrorActionPreference = 'Stop'
$public = Join-Path $PSScriptRoot '..\web\public'
$env:PORTHOG_SITE = 'http://127.0.0.1:8765'
$env:PORTHOG_DIR = Join-Path ([IO.Path]::GetTempPath()) "porthog check $PID"
$before = (Get-Item HKCU:\Environment).GetValue('Path', '', 'DoNotExpandEnvironmentNames')

$server = Start-Process python -ArgumentList '-m http.server 8765 --bind 127.0.0.1' -WorkingDirectory $public -PassThru -WindowStyle Hidden
try {
  $script = $null
  foreach ($try in 1..100) {
    try { $script = (New-Object Net.WebClient).DownloadString("$env:PORTHOG_SITE/install.ps1"); break }
    catch { Start-Sleep -Milliseconds 200 }
  }

  $script | Invoke-Expression
  porthog --version
  if ($LASTEXITCODE -ne 0) { throw 'The installed program does not run' }

  # An update must work while the old one runs.
  $program = Join-Path $env:PORTHOG_DIR 'porthog.exe'
  $running = Start-Process $program -ArgumentList 'ui --no-open --port 7698' -PassThru -WindowStyle Hidden
  Start-Sleep 1
  $script | Invoke-Expression
  if ($running.HasExited) { throw 'The update stopped the program' }
  Stop-Process $running -Force
  $path = (Get-Item HKCU:\Environment).GetValue('Path', '', 'DoNotExpandEnvironmentNames')
  if (@($path -split ';' | Where-Object { $_ -eq $env:PORTHOG_DIR }).Count -ne 1) { throw "Wrong Path: $path" }
  if (-not $path.StartsWith($before.TrimEnd(';'))) { throw "Lost a part of Path: $before became $path" }

  # A damaged download must not be installed.
  Remove-Item $program
  foreach ($file in Get-Item "$public\download\*.zip") {
    $good = [IO.File]::ReadAllBytes($file)
    [IO.File]::WriteAllBytes($file, $good + [byte[]](1, 2, 3))
    $message = ''
    try { $script | Invoke-Expression } catch { $message = "$_" }
    [IO.File]::WriteAllBytes($file, $good)
    if ($message -notlike '*damaged*' -or (Test-Path $program)) { throw "Installed a damaged download: $message" }
  }
  Write-Host 'The installer works'
} finally {
  Stop-Process $server -Force
}
