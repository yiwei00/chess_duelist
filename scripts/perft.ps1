param([string]$Depth, [string]$Fen, [string]$Moves = "")

$scriptDir = split-path -parent $MyInvocation.MyCommand.Definition

$perftBin = "$scriptDir\..\target\release\chess_duelist.exe"

$perftArgs = @("-f", $Fen, "-d", $Depth)
$moveList = @($Moves -split '\s+' | Where-Object { $_ })
if ($moveList.Count -gt 0) { $perftArgs += "-m"; $perftArgs += $moveList }

& $perftBin @perftArgs