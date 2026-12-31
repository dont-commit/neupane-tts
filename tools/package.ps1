# Run from the repository root after building app/NeupaneTTS.exe and app/runner-mp3.exe.
param([string]$Output='dist/V1.5',[string]$Binary='app/NeupaneTTS.exe',[string]$Ipa='app/runner-ipa.exe')
$ErrorActionPreference='Stop'
$stage="target\bundle-$([DateTime]::UtcNow.Ticks)"
New-Item -ItemType Directory -Force $stage,$Output,"$stage\licenses" | Out-Null
Copy-Item -LiteralPath $Binary -Destination "$stage/NeupaneTTS.exe"
Copy-Item app/runner-mp3.exe,$Ipa,tools/optional-engines.ps1,app/onnxruntime.dll,app/onnxruntime_providers_shared.dll,LICENSE,RUNNER.md,LICENSING.md,NOTICE $stage
Copy-Item licenses/*.txt "$stage/licenses/"
New-Item -ItemType Directory -Force "$stage/licenses/rebuild/src/bin"|Out-Null
Copy-Item Cargo.toml,Cargo.lock,build.rs "$stage/licenses/rebuild/"
Copy-Item src/bin/runner-mp3.rs "$stage/licenses/rebuild/src/bin/"
Copy-Item target/deps/LICENSE "$stage\licenses\ONNXRuntime.txt"
Copy-Item target/deps/ThirdPartyNotices.txt "$stage\licenses\ONNXRuntime-ThirdParty.txt"
$meta=cargo metadata --format-version 1 --no-default-features --locked --filter-platform ((rustc -vV | Select-String "^host: ").Line.Substring(6)) | ConvertFrom-Json -AsHashtable
if($LASTEXITCODE){throw 'Missing cargo metadata'}
$listing=foreach($n in $meta.packages){
 $source=Split-Path $n.manifest_path
 $folder="$stage\licenses\$($n.name)-$($n.version)"
 if($n.name -eq 'epaint_default_fonts'){
  New-Item -Type Directory -Force $folder|Out-Null
  $fonts=Get-ChildItem -LiteralPath $source -Recurse -File -Filter '*.txt'
  if($fonts.Count -lt 4){throw 'Missing font notices'}
  Copy-Item -LiteralPath $fonts.FullName -Destination $folder
 }
 $licenses=Get-ChildItem $source -File | Where-Object Name -Match '^(LICENSE|COPYING|NOTICE|COPYRIGHT|UNLICENSE)'
 if($licenses){New-Item -Type Directory -Force $folder | Out-Null;Copy-Item -LiteralPath $licenses.FullName -Destination $folder}
 if($n.name -eq 'shine-rs' -or $n.license -eq 'MPL-2.0'){New-Item -Type Directory -Force $folder|Out-Null;Copy-Item -LiteralPath "$source\src","$source\Cargo.toml" -Recurse -Destination $folder;if($n.name -eq 'shine-rs'){Copy-Item src/bin/runner-mp3.rs $folder}}
 if(!$n.license -and $n.license_file){$n.license="See $($n.license_file)"}
 "$($n.name) $($n.version) $($n.license) $($n.repository)"
}
$listing | Set-Content "$stage\licenses\Rust-packages.txt" -Encoding utf8
$zip=Join-Path $Output 'NeupaneTTS-Windows-x64.zip'
$installer=Join-Path $Output 'NeupaneTTS-Setup.exe'
tar.exe -a -cf $zip -C $stage .
if($LASTEXITCODE){throw 'Packaging failed'}
$env:RUNNER_ARCHIVE=(Resolve-Path -LiteralPath $zip).Path
rustc --edition 2024 -C opt-level=s -C strip=symbols tools/setup.rs -o $installer
if($LASTEXITCODE){throw 'Installer build failed'}
& "$PSScriptRoot/brand.ps1" $installer
Get-FileHash $zip,$installer | ForEach-Object {"$($_.Hash)  $([IO.Path]::GetFileName($_.Path))"} | Set-Content (Join-Path $Output 'SHA256SUMS.txt') -Encoding ascii
