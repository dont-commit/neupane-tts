param([string]$Output='dist/V1.5')
$ErrorActionPreference='Stop'
New-Item -ItemType Directory -Force $Output,target|Out-Null
$files=git -c core.quotepath=false ls-tree -r --name-only HEAD
if($LASTEXITCODE -or !$files){throw 'Source listing failed'}
if(git status --porcelain --untracked-files=no){throw "Build packages from a clean checkout."}
if($files -match '(^|/)(\.env(\.[^/]*)?$|Data/|target/|dist/|app/|engines/|UI-Concepts/|\.impeccable/(review|audit)/)|\.(onnx|safetensors|gguf|dll|exe|bin|pfx|key|pem|part|p12)$'){throw 'Review untracked or binary files before packaging.'}
$files|Set-Content target/source-files.txt -Encoding utf8NoBOM
git archive --format=zip -o "$Output/NeupaneTTS-Source.zip" HEAD
if($LASTEXITCODE){throw 'Source packaging failed'}
$contents=tar.exe -tf "$Output/NeupaneTTS-Source.zip" | Where-Object {$_ -notmatch '/$'}
if($LASTEXITCODE -or (Compare-Object $contents $files)){throw 'Source contents mismatch'}
$all='NeupaneTTS-Setup.exe','NeupaneTTS-Windows-x64.zip','NeupaneTTS-Source.zip'
$all|ForEach-Object{"$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $Output $_)).Hash)  $_"}|Set-Content "$Output/SHA256SUMS.txt" -Encoding ascii
foreach($line in Get-Content "$Output/SHA256SUMS.txt"){
 $hash,$name=$line -split '  ',2
 if((Get-FileHash -LiteralPath (Join-Path $Output $name)).Hash -ne $hash){throw "Checksum mismatch: $name"}
}
Write-Output "Verified three SHA-256 checksums and $($files.Count) source files."
