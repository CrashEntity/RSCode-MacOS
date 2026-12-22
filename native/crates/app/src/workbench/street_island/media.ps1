$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$manager=[Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager,Windows.Media.Control,ContentType=WindowsRuntime]
$props=[Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties,Windows.Media.Control,ContentType=WindowsRuntime]
$method=[System.WindowsRuntimeSystemExtensions].GetMethods()|Where-Object {$_.Name -eq 'AsTask' -and $_.IsGenericMethod -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'}|Select-Object -First 1
function Read-Result($op,$type){$task=$method.MakeGenericMethod($type).Invoke($null,@($op));if(!$task.Wait(3000)){throw 'timeout'};$task.Result}
$m=Read-Result ($manager::RequestAsync()) $manager
Add-Type -AssemblyName System.Drawing
$streamType=[Windows.Storage.Streams.IRandomAccessStreamWithContentType,Windows.Storage.Streams,ContentType=WindowsRuntime]
function Get-Cover($thumb){
 if(!$thumb){return ''}
 try{
 $raw=Read-Result ($thumb.OpenReadAsync()) $streamType
 $stream=([IO.WindowsRuntimeStreamExtensions].GetMethods()|Where-Object {$_.Name -eq "AsStream" -and $_.GetParameters().Length -eq 1}).Invoke($null,@($raw.psobject.BaseObject))
 $im=[Drawing.Image]::FromStream($stream)
 $bmp=New-Object Drawing.Bitmap(128,128)
 $g=[Drawing.Graphics]::FromImage($bmp)
 $g.InterpolationMode='HighQualityBicubic'
 $k=128/[math]::Min($im.Width,$im.Height)
 $g.DrawImage($im,[single](64-$im.Width*$k/2),[single](64-$im.Height*$k/2),[single]($im.Width*$k),[single]($im.Height*$k))
 $out=New-Object IO.MemoryStream
 $bmp.Save($out,[Drawing.Imaging.ImageFormat]::Jpeg)
 return [Convert]::ToBase64String($out.ToArray())
 }catch{return ""}finally{foreach($obj in @($g,$bmp,$im,$out,$stream)){if($obj){$obj.Dispose()}}}
}
$lastKey='';$lastSession=$null;$art=''
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
while($null -ne ($cmd=[Console]::ReadLine())){
 try{
 if($lastSession){
 if($cmd -match '^seek:([0-9]{1,7})$' -and $lastSession.GetPlaybackInfo().Controls.IsPlaybackPositionEnabled){
    $ratio=[Math]::Min(1.0,([double]$Matches[1]/1000000.0))
    $timeline=$lastSession.GetTimelineProperties()
    $ticks=[long]($timeline.StartTime.Ticks+($timeline.EndTime.Ticks-$timeline.StartTime.Ticks)*$ratio)
    if($timeline.EndTime -gt $timeline.StartTime){$null=Read-Result ($lastSession.TryChangePlaybackPositionAsync($ticks)) ([bool])}
 }
 switch($cmd){
 'prev' {$null=Read-Result ($lastSession.TrySkipPreviousAsync()) ([bool])}
 'next' {$null=Read-Result ($lastSession.TrySkipNextAsync()) ([bool])}
 'toggle' {if($lastSession.GetPlaybackInfo().PlaybackStatus.ToString() -eq 'Playing'){$null=Read-Result ($lastSession.TryPauseAsync()) ([bool])}else{$null=Read-Result ($lastSession.TryPlayAsync()) ([bool])}}
 }}
 $session=$null
 foreach($x in @($m.GetCurrentSession())+@($m.GetSessions())){
 if(!$x){continue}
 $state=$x.GetPlaybackInfo().PlaybackStatus.ToString()
 if($state -eq 'Playing'){$session=$x;break}
 if(!$session -and $state -eq 'Paused' -and $lastSession -and $x.SourceAppUserModelId -eq $lastSession.SourceAppUserModelId){$session=$x}
 }
 if(!$session){$lastSession=$null;[Console]::WriteLine('{}');continue}
 $lastSession=$session
 $p=Read-Result ($session.TryGetMediaPropertiesAsync()) $props
 $key=$session.SourceAppUserModelId+$p.Title+$p.Artist
 if($key -ne $lastKey -or (!$art -and $p.Thumbnail)){$art=Get-Cover $p.Thumbnail;$lastKey=$key}
 $info=$session.GetPlaybackInfo();$c=$info.Controls;$t=$session.GetTimelineProperties()
 $playing=$info.PlaybackStatus.ToString() -eq 'Playing'
 $pos=($t.Position-$t.StartTime).TotalSeconds
 $age=([DateTimeOffset]::Now-$t.LastUpdatedTime).TotalSeconds
 if($playing -and $age -gt 0 -and $age -lt 86400){$pos+=$age*$(if($null -eq $info.PlaybackRate){1}else{$info.PlaybackRate})}
 $item=@{title=$p.Title;artist=$p.Artist;app=$session.SourceAppUserModelId;playing=$playing;position=$pos;duration=($t.EndTime-$t.StartTime).TotalSeconds;seek=$c.IsPlaybackPositionEnabled;prev=$c.IsPreviousEnabled;next=$c.IsNextEnabled;toggle=($c.IsPauseEnabled -or $c.IsPlayEnabled -or $c.IsPlayPauseToggleEnabled);art=$art}
 [Console]::WriteLine(($item|ConvertTo-Json -Compress))
 }catch{[Console]::WriteLine('{}')}
}
