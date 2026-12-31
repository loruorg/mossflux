# Installs the newest mossflux release for Windows, in PowerShell:
#   irm https://mossflux.com/install.ps1 | iex
# It checks the SHA-256 sum, puts mossflux.exe in %LOCALAPPDATA%\Programs\mossflux
# and adds that folder to your Path. To remove mossflux, delete the folder.
& {
  $ErrorActionPreference = 'Stop'
  $ProgressPreference = 'SilentlyContinue' # the progress bar slows downloads in PowerShell 5.1
  [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

  # 40 is PF_AVX2_INSTRUCTIONS_AVAILABLE.
  $cpu = Add-Type -PassThru -Namespace Mossflux -Name Cpu -MemberDefinition '[DllImport("kernel32.dll")] public static extern bool IsProcessorFeaturePresent(uint feature);'
  if (-not [Environment]::Is64BitOperatingSystem -or -not $cpu::IsProcessorFeaturePresent(40)) {
    throw 'mossflux: the binary needs 64-bit Windows and a CPU with AVX2. Build it with Rust: cargo install mossflux-cli'
  }

  $release = 'https://github.com/loruorg/mossflux/releases/latest/download'
  $archive = 'mossflux-x86_64-pc-windows-msvc.zip'
  $dir = Join-Path $env:LOCALAPPDATA 'Programs\mossflux'
  $tmp = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
  New-Item -ItemType Directory -Path $tmp | Out-Null
  try {
    foreach ($file in $archive, 'SHA256SUMS') {
      Invoke-WebRequest -UseBasicParsing "$release/$file" -OutFile (Join-Path $tmp $file)
    }
    $sum = (Get-FileHash -Algorithm SHA256 (Join-Path $tmp $archive)).Hash.ToLower()
    if ((Get-Content (Join-Path $tmp 'SHA256SUMS')) -notcontains "$sum  $archive") {
      throw "mossflux: the SHA-256 sum of $archive is wrong, so nothing was installed. Run the command again"
    }
    Expand-Archive (Join-Path $tmp $archive) (Join-Path $tmp 'files')
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    Copy-Item -Force (Join-Path $tmp 'files\mossflux.exe') $dir
  } finally {
    Remove-Item -Recurse -Force $tmp
  }

  # Read and write the raw value, so that entries such as %USERPROFILE%\bin stay as they are.
  $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
  $path = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
  if (($path -split ';') -notcontains $dir) {
    $key.SetValue('Path', (@($path.TrimEnd(';'), $dir) -ne '' -join ';'), 'ExpandString')
    # Any change through this call tells open programs to read the Path again.
    [Environment]::SetEnvironmentVariable('MossfluxInstall', $null, 'User')
  }
  $key.Close()
  if (($env:Path -split ';') -notcontains $dir) { $env:Path += ";$dir" }
  Write-Host "Installed $(& (Join-Path $dir 'mossflux.exe') --version) in $dir"
}
