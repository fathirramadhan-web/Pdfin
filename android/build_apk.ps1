$ErrorActionPreference = "Stop"

$Sdk = "H:\Android\Sdk"
$BuildTools = "$Sdk\build-tools\36.0.0"
$PlatformJar = "$Sdk\platforms\android-35\android.jar"
$JdkBin = "C:\Program Files\Java\jdk-21\bin"

$Root = "f:\Pdfin"
$AndroidDir = "$Root\android"
$BuildDir = "$Root\target\android-apk"
$ResZip = "$BuildDir\res.zip"
$GenDir = "$BuildDir\gen"
$ClassesDir = "$BuildDir\classes"
$DexDir = "$BuildDir\dex"
$SoPath = "$Root\target\x86_64-linux-android\release\libpdfin_android.so"

if (-not (Test-Path $SoPath)) {
    throw "Native library not found at $SoPath"
}

Remove-Item -Recurse -Force $BuildDir -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $BuildDir, $GenDir, $ClassesDir, $DexDir | Out-Null

Write-Host "[1/6] Compiling Android resources with aapt2..."
& "$BuildTools\aapt2.exe" compile --dir "$AndroidDir\res" -o $ResZip
if ($LASTEXITCODE -ne 0) { throw "aapt2 compile failed" }

Write-Host "[2/6] Linking resources and manifest..."
& "$BuildTools\aapt2.exe" link `
    -o "$BuildDir\base.apk" `
    -I $PlatformJar `
    --manifest "$AndroidDir\AndroidManifest.xml" `
    --java $GenDir `
    --min-sdk-version 24 `
    --target-sdk-version 35 `
    $ResZip
if ($LASTEXITCODE -ne 0) { throw "aapt2 link failed" }

Write-Host "[3/6] Compiling Java sources..."
$JavaFiles = @(
    "$AndroidDir\src\com\pdfin\app\MainActivity.java"
) + (Get-ChildItem -Recurse -Filter "*.java" $GenDir | ForEach-Object { $_.FullName })

& "$JdkBin\javac.exe" --release 11 -classpath $PlatformJar -d $ClassesDir @JavaFiles
if ($LASTEXITCODE -ne 0) { throw "javac failed" }

Write-Host "[4/6] Converting classes to DEX with d8..."
$ClassFiles = Get-ChildItem -Recurse -Filter "*.class" $ClassesDir | ForEach-Object { $_.FullName }
& "$BuildTools\d8.bat" --min-api 24 --lib $PlatformJar --output $DexDir @ClassFiles
if ($LASTEXITCODE -ne 0) { throw "d8 failed" }

Write-Host "[5/6] Packaging classes.dex and lib/x86_64/libpdfin_android.so..."
$PyPack = @"
import zipfile, shutil
shutil.copyfile(r'$BuildDir\base.apk', r'$BuildDir\unaligned.apk')
with zipfile.ZipFile(r'$BuildDir\unaligned.apk', 'a') as zf:
    zf.write(r'$DexDir\classes.dex', 'classes.dex', compress_type=zipfile.ZIP_DEFLATED)
    zf.write(r'$SoPath', 'lib/x86_64/libpdfin_android.so', compress_type=zipfile.ZIP_STORED)
"@
python -c $PyPack
if ($LASTEXITCODE -ne 0) { throw "APK zip packaging failed" }

Write-Host "[6/6] Aligning and signing APK..."
& "$BuildTools\zipalign.exe" -p -f 4 "$BuildDir\unaligned.apk" "$BuildDir\aligned.apk"
if ($LASTEXITCODE -ne 0) { throw "zipalign failed" }

$Keystore = "$BuildDir\debug.keystore"
if (-not (Test-Path $Keystore)) {
    & "$JdkBin\keytool.exe" -genkeypair -v `
        -keystore $Keystore `
        -storepass android `
        -alias androiddebugkey `
        -keypass android `
        -keyalg RSA `
        -keysize 2048 `
        -validity 10000 `
        -dname "CN=Pdfin Debug,O=Pdfin,C=ID"
    if ($LASTEXITCODE -ne 0) { throw "keytool failed" }
}

$OutApk = "$Root\target\pdfin.apk"
& "$BuildTools\apksigner.bat" sign `
    --ks $Keystore `
    --ks-pass pass:android `
    --ks-key-alias androiddebugkey `
    --key-pass pass:android `
    --out $OutApk `
    "$BuildDir\aligned.apk"
if ($LASTEXITCODE -ne 0) { throw "apksigner failed" }

Write-Host "APK ready: $OutApk"
