$ErrorActionPreference='Stop'
$dir="$PSScriptRoot\..\target\checks"
New-Item -ItemType Directory -Force $dir | Out-Null
foreach($ext in 'md','txt'){'Hello friends' | Set-Content "$dir/input.$ext" -Encoding ascii}
Add-Type -AssemblyName System.IO.Compression.FileSystem
function Write-Fixture([string]$name,$entries) {
 $archive=[IO.Compression.ZipArchive]::new([IO.File]::Create("$dir/$name"),[IO.Compression.ZipArchiveMode]::Create)
 foreach($key in $entries.Keys){$out=[IO.StreamWriter]::new($archive.CreateEntry($key).Open());$out.Write($entries[$key]);$out.Dispose()}
 $archive.Dispose()
}
Write-Fixture input.docx @{'word/document.xml'='<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>Hello there</w:t></w:r></w:p><w:p><w:pPr><w:numPr><w:numId w:val="1"/></w:numPr></w:pPr><w:r><w:t>First</w:t></w:r></w:p><w:tbl><w:tr><w:tc><w:p><w:r><w:t>A</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>B</w:t></w:r></w:p></w:tc></w:tr></w:tbl></w:body></w:document>'}
Write-Fixture input.epub @{'OEBPS/ch.xhtml'='<html><body><p>Hello again</p></body></html>'; 'OEBPS/Two words.xhtml'='<p>Second</p>'; 'OEBPS/book.opf'='<package><manifest><item id="two" href="Two%20words.xhtml#start"/><item id="start" href="ch.xhtml"/></manifest><spine><itemref idref="start"/><itemref idref="two"/><itemref idref="start" linear="no"/></spine></package>'}
$content="BT /F1 24 Tf 72 680 Td (Hello World) Tj ET"
$pdf="%PDF-1.4\n".Replace('\n',"`n")
$objects=@('<< /Type /Catalog /Pages 2 0 R >>','<< /Type /Pages /Kids [3 0 R] /Count 1 >>','<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>','<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>',"<< /Length $($content.Length) >>`nstream`n$content`nendstream")
$xref="xref`n0 6`n0000000000 65535 f `n"
for($i=0;$i -lt 5;$i++){$xref+=$pdf.Length.ToString('0000000000')+" 00000 n `n";$pdf+="$($i+1) 0 obj`n$($objects[$i])`nendobj`n"}
$pdf+=$xref+"trailer`n<< /Root 1 0 R /Size 6 >>`nstartxref`n$($pdf.Length)`n%%EOF`n"
[IO.File]::WriteAllText("$dir/input.pdf",$pdf)
