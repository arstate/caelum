param(
    [string]$ExtensionId = ""
)

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$PyHost = Join-Path $ScriptDir "caelum_updater.py"
$BatHost = Join-Path $ScriptDir "caelum_updater.bat"
$ManifestPath = Join-Path $ScriptDir "com.caelum.updater.json"

if ([string]::IsNullOrWhiteSpace($ExtensionId)) {
    $ExtensionId = Read-Host "Enter Caelum Extension ID (32-char ID from chrome://extensions)"
}
$ExtensionId = $ExtensionId.Trim()
if ([string]::IsNullOrWhiteSpace($ExtensionId)) {
    throw "Extension ID is required."
}

$PyCmd = ""
$PyLauncher = Get-Command py -ErrorAction SilentlyContinue
if ($PyLauncher) {
    $PyCmd = "`"$($PyLauncher.Source)`" -3"
} else {
    $PythonExe = Get-Command python -ErrorAction SilentlyContinue
    if ($PythonExe) {
        $PyCmd = "`"$($PythonExe.Source)`""
    } else {
        throw "Python 3 is required. Install Python 3 from python.org or Microsoft Store first."
    }
}

$BatContent = "@echo off`r`n$PyCmd -u `"$PyHost`" %*`r`n"
[System.IO.File]::WriteAllText($BatHost, $BatContent, [System.Text.Encoding]::ASCII)

$ManifestObj = @{
    name = "com.caelum.updater"
    description = "Caelum Prompt Studio Auto-Updater"
    path = $BatHost
    type = "stdio"
    allowed_origins = @("chrome-extension://$ExtensionId/")
}
$ManifestJson = $ManifestObj | ConvertTo-Json -Depth 4
[System.IO.File]::WriteAllText($ManifestPath, $ManifestJson, (New-Object System.Text.UTF8Encoding $false))

$RegPaths = @(
    "HKCU:\Software\Google\Chrome\NativeMessagingHosts\com.caelum.updater",
    "HKCU:\Software\Microsoft\Edge\NativeMessagingHosts\com.caelum.updater",
    "HKCU:\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\com.caelum.updater"
)

foreach ($RegPath in $RegPaths) {
    New-Item -Path $RegPath -Force | Out-Null
    Set-ItemProperty -Path $RegPath -Name "(Default)" -Value $ManifestPath
    Write-Host "Registered: $RegPath -> $ManifestPath"
}

Write-Host "Caelum Native Updater installed for extension: $ExtensionId"
