param([switch]$Forcar)
$ErrorActionPreference = "Stop"
$dir = Split-Path -Parent $MyInvocation.MyCommand.Path
$bin = Join-Path $dir "bin"
if (-not (Test-Path $bin)) { New-Item -ItemType Directory -Path $bin | Out-Null }
$ProgressPreference = "SilentlyContinue"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

# Versoes e hashes fixos (confira com os valores do LEIA-ME.txt)
$HASH_YTDLP   = "4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6"
$HASH_FFZIP   = "b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd"
$HASH_FFMPEG  = "ed8f66cb877087a96f5bbb40a2944f0e764f2ad8870d5cb647360d912e62bc07"
$HASH_FFPROBE = "df0199f606faa88e9ad192732a7c3987acfb647663534c297772e17730611a08"
$HASH_DENOZIP = "efdeb5d780faba02b4af2dddaaae6b360c188f97f0e43774df56e0240b7aeade"
$HASH_DENO    = "0c4af03c7512cd49fb3133539a75d4df13359ea4dc60fbf0029c8303ec061b88"

function Sha256([string]$p) { return (Get-FileHash -Algorithm SHA256 -Path $p).Hash.ToLower() }

function Baixar([string]$nome, [string]$url, [string]$destino, [string]$hashEsperado) {
    Write-Host ("[..] Baixando " + $nome + " ...")
    $tmp = $destino + ".parcial"
    if (Test-Path $tmp) { Remove-Item -Force $tmp }
    Invoke-WebRequest -Uri $url -OutFile $tmp -UseBasicParsing
    $h = Sha256 $tmp
    if ($h -ne $hashEsperado) {
        Remove-Item -Force $tmp -ErrorAction SilentlyContinue
        throw ("SHA-256 nao confere para " + $nome + ". Download incompleto ou arquivo diferente do esperado.")
    }
    Move-Item -Force $tmp $destino
    Write-Host ("[ok] " + $nome)
}

$tmpRoot = Join-Path $env:TEMP ("extrator_" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $tmpRoot | Out-Null
try {
    # ---- yt-dlp.exe
    $yt = Join-Path $bin "yt-dlp.exe"
    if ($Forcar -or (-not (Test-Path $yt)) -or ((Sha256 $yt) -ne $HASH_YTDLP)) {
        Baixar "yt-dlp.exe" "https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/yt-dlp.exe" $yt $HASH_YTDLP
    } else {
        Write-Host "[ok] yt-dlp.exe ja esta correto"
    }

    # ---- ffmpeg.exe + ffprobe.exe (pacote ffmpeg-9.1 essentials do gyan.dev)
    $ff = Join-Path $bin "ffmpeg.exe"
    $fp = Join-Path $bin "ffprobe.exe"
    $ffOk = (-not $Forcar) -and (Test-Path $ff) -and ((Sha256 $ff) -eq $HASH_FFMPEG) -and (Test-Path $fp) -and ((Sha256 $fp) -eq $HASH_FFPROBE)
    if ($ffOk) {
        Write-Host "[ok] ffmpeg.exe e ffprobe.exe ja estao corretos"
    } else {
        Write-Host "[..] Baixando ffmpeg + ffprobe (cerca de 120 MB) ..."
        $zip = Join-Path $tmpRoot "ffmpeg.zip"
        Invoke-WebRequest -Uri "https://www.gyan.dev/ffmpeg/builds/packages/ffmpeg-9.1-essentials_build.zip" -OutFile $zip -UseBasicParsing
        if ((Sha256 $zip) -ne $HASH_FFZIP) { throw "SHA-256 do pacote ffmpeg nao confere." }
        $ext = Join-Path $tmpRoot "ff"
        Expand-Archive -Path $zip -DestinationPath $ext -Force
        $a = Get-ChildItem -Path $ext -Recurse -Filter "ffmpeg.exe" | Select-Object -First 1
        $b = Get-ChildItem -Path $ext -Recurse -Filter "ffprobe.exe" | Select-Object -First 1
        if ((-not $a) -or (-not $b)) { throw "ffmpeg.exe/ffprobe.exe nao encontrados no pacote." }
        Move-Item -Force $a.FullName $ff
        Move-Item -Force $b.FullName $fp
        if ((Sha256 $ff) -ne $HASH_FFMPEG) { throw "SHA-256 do ffmpeg.exe nao confere." }
        if ((Sha256 $fp) -ne $HASH_FFPROBE) { throw "SHA-256 do ffprobe.exe nao confere." }
        Write-Host "[ok] ffmpeg.exe e ffprobe.exe"
    }

    # ---- deno.exe (runtime JS usado pelo yt-dlp e pelo cookies.ts)
    $deno = Join-Path $bin "deno.exe"
    if ($Forcar -or (-not (Test-Path $deno)) -or ((Sha256 $deno) -ne $HASH_DENO)) {
        Write-Host "[..] Baixando deno (runtime JS, cerca de 44 MB) ..."
        $zip = Join-Path $tmpRoot "deno.zip"
        Invoke-WebRequest -Uri "https://github.com/denoland/deno/releases/download/v2.9.9/deno-x86_64-pc-windows-msvc.zip" -OutFile $zip -UseBasicParsing
        if ((Sha256 $zip) -ne $HASH_DENOZIP) { throw "SHA-256 do pacote deno nao confere." }
        $ext = Join-Path $tmpRoot "deno"
        Expand-Archive -Path $zip -DestinationPath $ext -Force
        $e = Get-ChildItem -Path $ext -Recurse -Filter "deno.exe" | Select-Object -First 1
        if (-not $e) { throw "deno.exe nao encontrado no pacote." }
        Move-Item -Force $e.FullName $deno
        if ((Sha256 $deno) -ne $HASH_DENO) { throw "SHA-256 do deno.exe nao confere." }
        Write-Host "[ok] deno.exe"
    } else {
        Write-Host "[ok] deno.exe ja esta correto"
    }
}
finally {
    Remove-Item -Recurse -Force $tmpRoot -ErrorAction SilentlyContinue
}

Write-Host ""
Write-Host "Tudo pronto. Abra o ExtratorAudio.exe."
