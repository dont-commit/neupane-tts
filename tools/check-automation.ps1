param([string]$Exe='app/NeupaneTTS.exe',[string]$Assets="$pwd")
$ErrorActionPreference='Stop'
$exePath=(Resolve-Path -LiteralPath $Exe).Path
$folder="$pwd\target\automation-$([DateTime]::UtcNow.Ticks)"
New-Item -ItemType Directory $folder |Out-Null
$env:KOKORO_DATA=$folder
$env:KOKORO_ASSETS=$Assets
function Invoke-RunnerTest([string]$Params,[int]$Code=0){
 $proc=Start-Process $exePath -ArgumentList $Params -WindowStyle Hidden -PassThru
 if(!$proc.WaitForExit(180000)){throw "Timed out $Params"}
 if($proc.ExitCode -ne $Code){Get-Content "$folder/cli-error.log","$folder/panic.log" -ErrorAction Ignore;throw "Exit $($proc.ExitCode) $Params"}
}
New-Item -ItemType Directory "$folder/docs"|Out-Null
Set-Content "$folder/docs/Part.txt" 'A quick test.'
Set-Content "$folder/docs/Part.md" 'Another test.'
Invoke-RunnerTest "batch --folder ""$folder/docs"" --output ""$folder/out""" 1
if((Get-ChildItem "$folder/out").Count){throw 'Collision preflight failed'}
Rename-Item -LiteralPath "$folder/docs/Part.md" -NewName 'Two.md'
Invoke-RunnerTest "batch --folder ""$folder/docs"" --output ""$folder/out"" --captions srt --format flac"
if((Get-ChildItem "$folder/out").Count -ne 4){throw 'Missing batch output'}
$project='{"blocks":[{"voice":"af_heart","text":"A quick test."}]}'
Set-Content "$folder/project.json" $project -Encoding utf8NoBOM
Invoke-RunnerTest "render --project ""$folder/project.json"" --rate 48000 --stereo --output ""$folder/project.wav"" --words --captions vtt"
$pcm=[IO.File]::ReadAllBytes("$folder/project.wav")
if([BitConverter]::ToInt32($pcm,24) -ne 48000 -or $pcm[22] -ne 2 -or (Get-Content "$folder/project.words.json" -Raw|ConvertFrom-Json).Count -ne 3 -or !(Test-Path "$folder/project.vtt")){throw 'WAV or text output mismatch'}
Invoke-RunnerTest "render --text oops --output ""$folder/project.wav""" 1
Invoke-RunnerTest "render --text x --model invalid --output ""$folder/new.wav""" 1
'PASS batch, collisions, project, words, stereo WAV, VTT, invalid arguments'
$env:KOKORO_API_KEY=[guid]::NewGuid().ToString()
foreach($mode in 'health','unauthorized','origin','speech','v1/audio/speech'){
 $port=Get-Random -Minimum 35000 -Maximum 48000
 $proc=Start-Process $exePath -ArgumentList "serve --once --port $port" -WindowStyle Hidden -PassThru
 $headers=@{Authorization="Bearer $env:KOKORO_API_KEY"}
 if($mode -eq 'unauthorized'){$headers.Clear()}
 if($mode -eq 'origin'){$headers.Origin='http://localhost'}
 $endpoint=if($mode -in 'origin','unauthorized'){'speech'}else{$mode}
 $params=@{Uri="http://127.0.0.1:$port/$endpoint";Headers=$headers;TimeoutSec=120;SkipHttpErrorCheck=$true}
 if($mode -ne 'health'){$params.Method='Post';$params.ContentType='application/json';$params.Body='{"model":"kokoro","input":"A quick test.","voice":"af_heart"}'}
 for($attempt=0;$attempt -lt 40;$attempt++){
  try{$response=Invoke-WebRequest @params;break}catch{if($attempt -eq 39 -or $proc.HasExited){throw};Start-Sleep -Milliseconds 250}
 }
 $expected=if($mode -in 'origin','unauthorized'){400}else{200}
 if($response.StatusCode -ne $expected){throw "HTTP $mode $($response.StatusCode)"}
 if($mode -match 'speech'){
  if($response.RawContentLength -lt 3000){throw 'Audio missing'}
  $ext=if($mode -eq 'speech'){'wav'}else{'mp3'}
  [IO.File]::WriteAllBytes("$folder/response.$ext",$response.Content)
 }
 if(!$proc.WaitForExit(5000)){throw 'One-shot listener did not exit'}
 "PASS $mode"
}
$folder
