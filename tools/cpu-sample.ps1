while ($true) {
    $l = (Get-CimInstance Win32_Processor | Measure-Object -Property LoadPercentage -Average).Average
    Write-Output ("{0} CPU={1}%" -f (Get-Date -Format 'HH:mm:ss'), $l)
    Start-Sleep 2
}
