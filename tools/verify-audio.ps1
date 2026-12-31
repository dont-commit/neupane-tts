# Independent verification. Requires FFmpeg and FFprobe on PATH.
param([string]$Data='target/checks')
$ErrorActionPreference='Stop'
$dir=Get-ChildItem -LiteralPath $Data -Directory -Filter 'production-*' | Sort-Object Name -Descending | Select-Object -First 1
if(!$dir){throw 'Run the production check first'}
foreach($rate in 24000,44100,48000){
 foreach($channels in 1,2){
  $hashes=@{}
  foreach($ext in 'wav','flac','mp3'){
   $path=Join-Path $dir.FullName "voice-$rate-$channels.$ext"
   $info=ffprobe -v error -show_entries stream=codec_name,sample_rate,channels,bit_rate,duration -of json $path|ConvertFrom-Json
   if($LASTEXITCODE){throw "Probe failed $path"}
   $stream=$info.streams[0]
   if($stream.sample_rate -ne $rate -or $stream.channels -ne $channels){throw "Channel or rate mismatch $path"}
   if($ext -eq 'mp3'){
    $expected=if($rate -eq 24000){96000}else{192000}
    if($stream.bit_rate -ne $expected){throw "Bitrate mismatch $path"}
   }
   $hashes[$ext]=ffmpeg -nostdin -v error -i $path -acodec pcm_s16le -f hash -hash sha256 -
   if($LASTEXITCODE){throw "Decode failed $path"}
  }
  if($hashes.wav -ne $hashes.flac){throw "Lossless samples differ for $rate $channels"}
  "PASS $rate Hz, $channels channel(s), WAV and FLAC sample parity, MP3 decoding and bitrate"
 }
}
foreach($i in 0..3){
 $file=Join-Path $dir.FullName "master-$i.wav"
 $summary=ffmpeg -nostdin -hide_banner -i $file -af ebur128=peak=true -f null - 2>&1 | ForEach-Object {"$_"}
 if($LASTEXITCODE){throw "Failed to read $file"}
 $last=$summary|Select-Object -Last 13
 $peak=($last|Select-String 'Peak:\s+([-\d.]+) dBFS').Matches.Groups[1].Value
 $loud=($last|Select-String 'I:\s+([-\d.]+) LUFS').Matches.Groups[1].Value
 $target=@(-14,-16,-20,-14)[$i]
 $ceiling=@(-1.5,-1.5,-3,-1.5)[$i]
 if(!$peak -or !$loud -or [double]$peak -gt ($ceiling+0.2) -or [math]::Abs([double]$loud-$target) -gt 1.5){throw "Check master $i, $peak peak, $loud LUFS"}
 "PASS preset $i, $loud LUFS, $peak dBTP"
}
