#Requires -Version 5.1
<#
.SYNOPSIS
Signs this checkout in to GTAHub and pushes the prepared source mirror.

.DESCRIPTION
Prompts for a GTAHub username and access token (or password when two-factor
login is off). It checks the login with the GTAHub API, saves it in Git
Credential Manager, then pushes the mirror branch to rewarded/Victoria.
The token is not written to the repository or to the shell history.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\connect-gtahub.ps1

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\connect-gtahub.ps1 -NoPush
#>
param(
    [string]$Username = 'rewarded',
    [string]$Remote = 'gtahub',
    [string]$SourceBranch = 'gtahub-sync',
    [string]$TargetBranch = 'victoria-base',
    [switch]$NoPush
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$remoteUrl = 'https://git.gtahub.st/rewarded/victoria.git'

function Invoke-Git {
    param([Parameter(ValueFromRemainingArguments = $true)][string[]]$GitArgs)
    & git -C $repo @GitArgs
    if ($LASTEXITCODE -ne 0) {
        throw ("git " + ($GitArgs -join ' ') + " failed (exit $LASTEXITCODE).")
    }
}

if (-not (Test-Path -LiteralPath (Join-Path $repo 'scripts'))) {
    throw "Cannot find the repository root from $PSScriptRoot."
}

$existing = & git -C $repo remote get-url $Remote 2>$null
if ($LASTEXITCODE -ne 0 -or -not $existing) {
    Invoke-Git remote add $Remote $remoteUrl
}

$entered = Read-Host "GTAHub username [$Username]"
if (-not [string]::IsNullOrWhiteSpace($entered)) { $Username = $entered.Trim() }

$secure = Read-Host 'GTAHub access token (or password if two-factor login is off)' -AsSecureString
$bstr = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure)
try {
    $token = [Runtime.InteropServices.Marshal]::PtrToStringBSTR($bstr)
} finally {
    [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($bstr)
}
if ([string]::IsNullOrWhiteSpace($token)) { throw 'No access token was entered.' }

[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
$api = 'https://git.gtahub.st/api/v1/user'
$me = $null
try {
    $me = Invoke-RestMethod -Uri $api -Headers @{ Authorization = "token $token" } -TimeoutSec 30
} catch {
    $basic = [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes("${Username}:${token}"))
    try {
        $me = Invoke-RestMethod -Uri $api -Headers @{ Authorization = "Basic $basic" } -TimeoutSec 30
    } catch {
        throw 'GTAHub rejected the username or token. Use a GTAHub access token with repository write access.'
    }
}
if (-not $me -or -not $me.login) { throw 'GTAHub did not return the signed-in user.' }
$Username = $me.login

$credential = "protocol=https`nhost=git.gtahub.st`nusername=$Username`npassword=$token`n`n"
$oldEncoding = $OutputEncoding
try {
    $OutputEncoding = [Text.UTF8Encoding]::new($false)
    $credential | & git -C $repo credential approve
    if ($LASTEXITCODE -ne 0) { throw 'Could not save the GTAHub credential in Git Credential Manager.' }
} finally {
    $OutputEncoding = $oldEncoding
}
$credential = $null
$token = $null

Write-Host "Signed in to GTAHub as $($me.login). The token is saved in Git Credential Manager."
if ($NoPush) { return }

Invoke-Git push $Remote "${SourceBranch}:refs/heads/${TargetBranch}"
Write-Host "Pushed $SourceBranch to $Remote/$TargetBranch."
