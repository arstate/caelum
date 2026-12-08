$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $ScriptDir

if (Test-Path "dist") {
    Remove-Item -Recurse -Force "dist"
}

trunk build --release --public-url ./
if ($LASTEXITCODE -ne 0) {
    throw "trunk build failed"
}

$HtmlPath = Join-Path $ScriptDir "dist\sidepanel.html"
$AltHtmlPath = Join-Path $ScriptDir "dist\index.html"
if (-not (Test-Path $HtmlPath) -and (Test-Path $AltHtmlPath)) {
    Move-Item -Force $AltHtmlPath $HtmlPath
}

$Html = Get-Content -Path $HtmlPath -Raw -Encoding UTF8
$Pattern = '(?is)<script\s+type="module"(?![^>]*\bsrc=)[^>]*>(.*?)</script>'
$Matches = [regex]::Matches($Html, $Pattern)

if ($Matches.Count -gt 0) {
    $Scripts = @()
    foreach ($m in $Matches) {
        $body = $m.Groups[1].Value.Trim()
        if ($body.Length -gt 0) {
            $Scripts += $body
        }
    }
    $CombinedJs = ($Scripts -join "`n") + "`n"
    [System.IO.File]::WriteAllText((Join-Path $ScriptDir "dist\wasm_init.js"), $CombinedJs, (New-Object System.Text.UTF8Encoding $false))

    $script:Replaced = $false
    $Html = [regex]::Replace($Html, $Pattern, {
        param($m)
        if (-not $script:Replaced) {
            $script:Replaced = $true
            return '<script type="module" src="./wasm_init.js"></script>'
        }
        return ""
    })
    Write-Host "Extracted inline module script -> dist/wasm_init.js"
} else {
    Write-Host "No inline module script found in dist/sidepanel.html"
}

$Html = [regex]::Replace($Html, '\s+integrity="[^"]*"', '')
[System.IO.File]::WriteAllText($HtmlPath, $Html, (New-Object System.Text.UTF8Encoding $false))

Copy-Item "manifest.json" "dist\manifest.json" -Force
Copy-Item "chrome_bridge.js" "dist\chrome_bridge.js" -Force
Copy-Item "effort_slider.js" "dist\effort_slider.js" -Force
Copy-Item "styles.css" "dist\styles.css" -Force
Copy-Item "background.js" "dist\background.js" -Force
Copy-Item "content.js" "dist\content.js" -Force
Copy-Item "trends_injector.js" "dist\trends_injector.js" -Force

if (Test-Path "dist\.trunk-lock") {
    Remove-Item -Force "dist\.trunk-lock"
}
if (Test-Path "dist\icons") {
    Remove-Item -Recurse -Force "dist\icons"
}
Copy-Item -Recurse "icons" "dist\icons" -Force

if (Test-Path "dist\updater") {
    Remove-Item -Recurse -Force "dist\updater"
}
Copy-Item -Recurse "updater" "dist\updater" -Force

Write-Host "Build complete: $ScriptDir\dist"
