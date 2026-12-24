# Instala el launcher en una TV TCL compatible. En Windows: doble clic en INSTALAR.bat
# Opciones: -Mira (solo comprueba)  -Quita (vuelve al menu original)  -TV direccion  -Ciudad nombre  -Caja direccion  -Si (no preguntar)
param([switch]$Mira,[switch]$Quita,[switch]$Si,[string]$TV,[string]$Ciudad,[string]$Caja)
$ErrorActionPreference='Stop'; $Puerto=9377; $Aqui=$PSScriptRoot
try{[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12}catch{}
function Fuera($t){Write-Host "`n  X $t" -ForegroundColor Red; exit 1}
function Pide($t,$d=''){if($Si){return $d}; Write-Host "  $t" -NoNewline; $r=[Console]::ReadLine(); if($null -eq $r){return $d}; return $r.Trim()}
function Conecta($ip,$p,$ms){$c=New-Object Net.Sockets.TcpClient; try{$a=$c.ConnectAsync($ip,$p); if($a.Wait($ms) -and $c.Connected){return $c}}catch{}; $c.Close(); return $null}
# Manda una orden por telnet y devuelve la respuesta. Nunca prueba claves: si la TV pide una, se rinde.
function Orden($ip,$cmd,$seg=20){
  $c=Conecta $ip 23 4000; if(-not $c){return $null}
  try{
    $s=$c.GetStream(); $script:tx=New-Object Text.StringBuilder; $b=New-Object byte[] 8192
    $lee={param($fin,$t) $f=(Get-Date).AddSeconds($t)
      while((Get-Date) -lt $f){ if($script:tx.ToString().Contains($fin)){return $true}
        if(-not $s.DataAvailable){Start-Sleep -Milliseconds 40; continue}
        $n=$s.Read($b,0,8192); $i=0
        while($i -lt $n){ if($b[$i] -eq 255 -and $i+2 -lt $n -and $b[$i+1] -ge 251 -and $b[$i+1] -le 254){
            $r=switch($b[$i+1]){251{254} 252{254} 253{252} 254{252}}; $s.Write([byte[]](255,$r,$b[$i+2]),0,3); $i+=3 } else {[void]$script:tx.Append([char]$b[$i]); $i++} } }
      return $script:tx.ToString().Contains($fin)}
    if(-not (& $lee '# ' 4)){return $null}
    [void]$script:tx.Clear(); $o=[Text.Encoding]::UTF8.GetBytes("echo EMPI''EZA; $cmd; echo TER''MINA`n"); $s.Write($o,0,$o.Length)
    if(-not (& $lee "TERMINA`r`n" $seg)){return $null}
    $r=$script:tx.ToString().Replace("`r",''); $k=$r.IndexOf("EMPIEZA`n"); if($k -ge 0){$r=$r.Substring($k+8)}; return $r.Substring(0,$r.IndexOf("TERMINA`n")).Trim()
  }finally{$c.Close()}
}
$Prueba="[ -x /applications/bin/autorun ] && echo ES''_TCL"
function EsTV($ip){$r=Orden $ip $Prueba 6; return ($r -and $r.Contains('ES_TCL'))}
function Busca{
  $u=New-Object Net.Sockets.UdpClient; try{$u.Connect('192.0.2.1',9); $yo=$u.Client.LocalEndPoint.Address.ToString()}catch{Fuera 'esta computadora no tiene red.'}finally{$u.Close()}
  $red=$yo.Substring(0,$yo.LastIndexOf('.')); Write-Host "  Buscando la TV en tu red ($red.x)..."
  $l=foreach($i in 1..254){$c=New-Object Net.Sockets.TcpClient; @{ip="$red.$i";c=$c;t=$c.ConnectAsync("$red.$i",23)}}; Start-Sleep -Milliseconds 1500
  $si=@($l | Where-Object {$_.t.Status -eq 'RanToCompletion'} | ForEach-Object {$_.ip}); foreach($x in $l){$x.c.Close()}; return @($si | Where-Object {EsTV $_})
}
# La TV escucha y la computadora se conecta a ella: asi el cortafuegos no estorba.
function Manda($ip,$archivo,$destino){
  [void](Orden $ip "rm -rf $destino $destino.fin; { nohup sh -c 'nc -l -p $Puerto </dev/null >$destino; echo 1 >$destino.fin' >/dev/null 2>&1 & }" 10)
  $c=$null; foreach($k in 1..20){Start-Sleep -Milliseconds 400; $c=Conecta $ip $Puerto 3000; if($c){break}}; if(-not $c){Fuera 'la TV no abrio la entrada para recibir los archivos.'}
  $s=$c.GetStream(); $f=[IO.File]::OpenRead($archivo); try{$f.CopyTo($s)}finally{$f.Close()}; $s.Flush(); $c.Client.Shutdown('Send'); try{$s.ReadTimeout=60000; [void]$s.ReadByte()}catch{}; $c.Close()
  $m=(Get-FileHash -Algorithm MD5 -LiteralPath $archivo).Hash.ToLower()
  $r=Orden $ip "n=0; while [ ! -e $destino.fin ] && [ `$n -lt 60 ]; do n=`$((n+1)); sleep 1; done; rm -f $destino.fin; md5sum <$destino" 90; return ($r -and $r.Contains($m))
}
Write-Host "`n  Launcher para TV TCL`n"
$guion=Join-Path (Join-Path $Aqui 'tv') 'instalar.sh'; $paquete=Join-Path $Aqui 'paquete.tar'
if(-not (Test-Path $guion) -or -not (Test-Path $paquete)){Fuera 'faltan archivos. Descomprime TODO el .zip en una carpeta y vuelve a abrir INSTALAR.bat desde ahi.'}
if(-not $TV){$l=@(Busca); if($l.Count -eq 0){Fuera "no encontre una TV con el acceso abierto.`n    Revisa que este encendida y en el mismo Wi-Fi. Si aun asi no sale, tu modelo no deja entrar`n    y este launcher no se puede instalar en el."}
  $TV=$l[0]; if($l.Count -gt 1){$q=Pide "Hay varias: $($l -join ', '). Cual? " $l[0]; if($q){$TV=$q}}}
elseif(-not (EsTV $TV)){Fuera 'ese aparato no contesta o no es una TV compatible.'}
Write-Host "  TV en $TV"
if(-not (Manda $TV $guion '/tmp/tcl-mira.sh')){Fuera 'la TV no recibio bien la prueba; no cambie nada.'}
if($Quita){
  if((Pide 'Quitar el launcher y volver al menu original? (s/n) ' 's') -ne 's'){exit 0}
  $r=Orden $TV 'sh /tmp/tcl-mira.sh quita' 40; if(-not $r -or -not $r.Contains('LISTO')){Fuera "$r"}
  Write-Host "`n  OK Quitado. Apaga la TV, espera 10 segundos y enciendela.`n" -ForegroundColor Green; exit 0}
$r=Orden $TV 'sh /tmp/tcl-mira.sh mira; rm -f /tmp/tcl-mira.sh' 30; if(-not $r -or -not $r.Contains('COMPATIBLE')){Fuera "tu TV no es compatible y no cambie nada.`n    $r"}
$ya=$r.Contains('YA_INSTALADO'); Write-Host "  OK Es compatible$(if($ya){' (ya lo tiene: se actualizara y conservara tus ajustes)'})" -ForegroundColor Green
if($Mira){exit 0}
if(-not $Ciudad){$Ciudad=Pide 'Tu ciudad, para el clima? (Enter para dejarlo asi) '}
$lugar=$null
if($Ciudad){try{$g=Invoke-RestMethod -UseBasicParsing -TimeoutSec 10 ('https://geocoding-api.open-meteo.com/v1/search?count=5&language=es&name='+[Uri]::EscapeDataString($Ciudad)); $l=@($g.results | Where-Object {$_})
  if($l.Count -eq 0){Write-Host '  No encontre esa ciudad; el clima quedara como estaba.'}else{$k=0
    if($l.Count -gt 1 -and -not $Si){for($i=0;$i -lt $l.Count;$i++){Write-Host "    $($i+1). $($l[$i].name), $($l[$i].admin1) ($($l[$i].country))"}; $q=Pide 'Cual? [1] '; if($q -match '^[1-5]$' -and [int]$q -le $l.Count){$k=[int]$q-1}}
    $inv=[Globalization.CultureInfo]::InvariantCulture; $nom=$l[$k].name -replace "['""``\\$|]",' '; $lugar="$nom|$(([double]$l[$k].latitude).ToString('F5',$inv))|$(([double]$l[$k].longitude).ToString('F5',$inv))"; Write-Host "  Clima de $($l[$k].name)"}
 }catch{Write-Host '  No pude buscar la ciudad ahora; el clima quedara como estaba.'}}
if(-not $Caja){$Caja=Pide 'Direccion de tu TV Box Android en HDMI 2? (Enter si no tienes o no cambio) '}
if($Caja -and $Caja -notmatch '^(\d{1,3}\.){3}\d{1,3}$'){Fuera 'esa direccion no es valida; debe ser como 192.168.1.50'}
if((Pide 'Instalar ahora? (s/n) ' 's') -ne 's'){Write-Host '  No cambie nada.'; exit 0}
Write-Host "  Copiando $([int]((Get-Item $paquete).Length/1MB)) MB..."
if(-not (Manda $TV $paquete '/OAD/tcl-nuevo.tar')){[void](Orden $TV 'rm -f /OAD/tcl-nuevo.tar'); Fuera 'la copia llego incompleta; no cambie nada. Vuelve a intentar.'}
$x=''; if($lugar){$x+="printf %s '$lugar' >tcl-nuevo/ciudad; "}; if($Caja){$x+="echo $Caja >tcl-nuevo/caja.ip; "}
$r=Orden $TV "cd /OAD; rm -rf tcl-nuevo; tar xf tcl-nuevo.tar; rm -f tcl-nuevo.tar; ${x}sh tcl-nuevo/instalar.sh pon; rm -rf tcl-nuevo" 120
if(-not $r -or -not $r.Contains('LISTO')){Fuera "$r"}
Write-Host "`n  OK Instalado. Apaga la TV con el control, espera 10 segundos y enciendela.`n     Para volver al menu original: doble clic en QUITAR.bat`n" -ForegroundColor Green
