$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$r = Invoke-RestMethod 'https://api.github.com/repos/watggwp/DisIsCraft/releases/latest' -Headers @{'User-Agent'='DisIsCraft'} -TimeoutSec 30
if ($r.draft -or $r.prerelease -or $r.tag_name -notmatch '^v\d+\.\d+\.\d+$') { throw 'Invalid stable release' }
$assets = @($r.assets | Select-Object name, browser_download_url, size, digest)
$notes = [string]$r.body
if ($notes.Length -gt 8000) { $notes = $notes.Substring(0, 8000) }
[pscustomobject]@{tag_name=$r.tag_name;body=$notes;assets=$assets} | ConvertTo-Json -Depth 8 -Compress
