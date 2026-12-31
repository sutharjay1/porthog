# Installs Porthog on Windows: https://porthog.dev
#   irm https://porthog.dev/install.ps1 | iex

& {
  $ErrorActionPreference = 'Stop'
  # The progress bar makes downloads many times slower in Windows PowerShell.
  $ProgressPreference = 'SilentlyContinue'
  [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

  $site = if ($env:PORTHOG_SITE) { $env:PORTHOG_SITE } else { 'https://porthog.dev' }
  $dir = if ($env:PORTHOG_DIR) { $env:PORTHOG_DIR } else { "$env:LOCALAPPDATA\Programs\Porthog" }

  # A shell can run as another processor, so ask the computer itself.
  $processor = switch ([Environment]::GetEnvironmentVariable('PROCESSOR_ARCHITECTURE', 'Machine')) {
    'AMD64' { 'x86_64' }
    'ARM64' { 'arm64' }
    default { throw "Porthog has no download for the $_ processor." }
  }
  $file = "porthog-windows-$processor.zip"

  $temp = Join-Path ([IO.Path]::GetTempPath()) "porthog-$([Guid]::NewGuid())"
  New-Item -ItemType Directory -Path $temp | Out-Null
  try {
    # After a release, a server on the way can still hold the last download. It
    # has none under an address with the new checksum. The second try is for a
    # release that goes online at this moment.
    $good = $false
    foreach ($again in '', '&again=1') {
      if ($again) { Start-Sleep 3 }
      Invoke-WebRequest "$site/download/$file.sha256" -OutFile "$temp\$file.sha256" -UseBasicParsing
      $expected = (Get-Content "$temp\$file.sha256" -Raw).Substring(0, 64)
      Invoke-WebRequest "$site/download/${file}?sha256=$expected$again" -OutFile "$temp\$file" -UseBasicParsing
      $good = (Get-FileHash "$temp\$file" -Algorithm SHA256).Hash -eq $expected
      if ($good) { break }
    }
    if (-not $good) { throw 'The download is damaged. Run the command again.' }
    Expand-Archive "$temp\$file" "$temp\new"

    New-Item -ItemType Directory -Path $dir -Force | Out-Null
    $program = Join-Path $dir 'porthog.exe'
    # Windows does not replace a program that runs, but it does rename it.
    Remove-Item "$program.old" -Force -ErrorAction SilentlyContinue
    if (Test-Path $program) { Move-Item $program "$program.old" -Force }
    Move-Item "$temp\new\porthog.exe" $program
    Remove-Item "$program.old" -Force -ErrorAction SilentlyContinue
  } finally {
    Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue
  }

  $version = & $program --version
  Write-Host "Installed $version in $dir"

  # Read the list as it is written, because it can hold names such as %JAVA_HOME%.
  $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
  $path = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
  if (($path -split ';') -notcontains $dir) {
    $key.SetValue('Path', (@($path.TrimEnd(';'), $dir) -ne '' -join ';'), 'ExpandString')
    # Setting any variable tells open windows that the list has changed.
    [Environment]::SetEnvironmentVariable('PORTHOG_INSTALLED', $null, 'User')
    Write-Host 'Added that folder to your Path, so every new terminal finds porthog.'
  }
  $key.Close()
  if (($env:Path -split ';') -notcontains $dir) { $env:Path += ";$dir" }

  Write-Host 'Run porthog to see your ports, or porthog ui to see them in your browser.'
}
