# Build the Windows release and the signed feed consumed by installed clients.
param([string]$Key = "$env:USERPROFILE\.tauri\riemann\updater.key")

$ErrorActionPreference = 'Stop'
$backend = $env:RIEMANN_DEFAULT_BACKEND
Push-Location (Join-Path $PSScriptRoot '..\app')
try {
    $config = Get-Content -Raw 'src-tauri\tauri.conf.json' | ConvertFrom-Json
    if ((Get-Content -Raw -LiteralPath "$Key.pub").Trim() -cne $config.plugins.updater.pubkey) {
        throw 'The signing key must match the public key shipped to players.'
    }
    $version = (Get-Content -Raw 'package.json' | ConvertFrom-Json).version
    $env:RIEMANN_DEFAULT_BACKEND = 'https://35-211-234-65.sslip.io'
    $tauri = '.\node_modules\.bin\tauri.cmd'
    & $tauri build --ci
    if ($LASTEXITCODE -ne 0) { throw 'Tauri build failed' }

    $name = "Riemann_$($version)_x64-setup.exe"
    $folder = Resolve-Path '..\target\release\bundle\nsis'
    $installer = Join-Path $folder $name
    & $tauri signer sign --private-key-path $Key --app-version $version $installer
    if ($LASTEXITCODE -ne 0) { throw 'Updater signing failed' }

    $manifest = @{
        version = $version
        platforms = @{
            'windows-x86_64' = @{
                url = "https://github.com/koobzaar/Riemann/releases/download/v$version/$name"
                signature = (Get-Content -Raw -LiteralPath "$installer.sig").Trim()
            }
        }
    }
    $json = $manifest | ConvertTo-Json -Depth 4
    [IO.File]::WriteAllText((Join-Path $folder 'latest.json'), $json, [Text.UTF8Encoding]::new($false))
    Get-FileHash -LiteralPath $installer
} finally {
    $env:RIEMANN_DEFAULT_BACKEND = $backend
    Pop-Location
}
