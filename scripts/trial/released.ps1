# Tries one released program the way a user meets it: installs the newest release, opens it, reads it with a real
# screen reader (NVDA, without sound), shows it in a real contrast theme of Windows, and removes it again.
#
# It installs programs, changes the theme and presses keys, so it runs only on a computer of GitHub (trial.yml).
param([string]$Repo, [string]$Product, [string]$Exe, [string]$Out)

$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'This installs programs and changes the theme of Windows. Run the workflow "Try the released programs" instead.' }

Add-Type -AssemblyName System.Windows.Forms, System.Drawing, UIAutomationClient, UIAutomationTypes
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Win {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] public struct Contrast { public uint size; public uint flags; public string scheme; }
  [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)] static extern bool SystemParametersInfoW(uint action, uint size, ref Contrast value, uint how);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr window, int how);
  [DllImport("user32.dll")] static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);
  public static void Press(byte key) { keybd_event(key, 0, 0, UIntPtr.Zero); keybd_event(key, 0, 2, UIntPtr.Zero); }
  delegate bool Each(IntPtr window, IntPtr extra);
  [DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr extra);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out int process);
  [StructLayout(LayoutKind.Sequential)] struct Rect { public int left, top, right, bottom; }
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Rect rect);
  /// The window the user sees. These programs have hidden ones too, such as the one that a second start talks to.
  public static IntPtr WindowOf(int[] processes) {
    var found = IntPtr.Zero;
    EnumWindows((window, _) => {
      GetWindowThreadProcessId(window, out var process);
      if (Array.IndexOf(processes, process) < 0 || !IsWindowVisible(window) || !GetWindowRect(window, out var at)) return true;
      if (at.right - at.left < 200 || at.bottom - at.top < 200) return true;
      found = window; return false;
    }, IntPtr.Zero);
    return found;
  }
  /// Windows tells every open window, as it does when the user picks the theme.
  public static bool SetContrast(bool on) {
    var value = new Contrast { flags = on ? 1u : 0u, scheme = on ? "High Contrast Black" : "" };
    value.size = (uint)Marshal.SizeOf(value);
    return SystemParametersInfoW(0x43, value.size, ref value, 3);
  }
}
'@

$script:failed = 0
function Check([string]$What, [bool]$Ok, [string]$More = '') {
  if (-not $Ok) { $script:failed++ }
  "$($Ok ? 'PASS' : 'FAIL') $What$($More ? "  [$More]" : '')"
}
function Wait-Until([scriptblock]$Test, [int]$Seconds = 30) {
  $end = (Get-Date).AddSeconds($Seconds)
  while ((Get-Date) -lt $end) { if (& $Test) { return $true }; Start-Sleep -Milliseconds 250 }
  return $false
}
function Save-Screen([string]$Name) {
  $area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $picture = [System.Drawing.Bitmap]::new($area.Width, $area.Height)
  $brush = [System.Drawing.Graphics]::FromImage($picture)
  $brush.CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
  $picture.Save("$Out/$Name.png"); $brush.Dispose(); $picture.Dispose()
}
function Get-Listing {
  Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue |
    Where-Object { $_.DisplayIcon -like "*\$Exe*" -or $_.InstallLocation -like "*\$Product*" } | Select-Object -First 1
}
$kinds = 'Button', 'CheckBox', 'ComboBox', 'Edit', 'Hyperlink', 'ListItem', 'MenuItem', 'RadioButton', 'Slider', 'TabItem' |
  ForEach-Object { [System.Windows.Automation.ControlType]::$_ }
function Get-State($Part) {
  $way = $null
  if ($Part.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$way)) { return "$($way.Current.ToggleState)" }
  if ($Part.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$way)) { return $way.Current.IsSelected ? 'Chosen' : '' }
}
# Everything in the window that can be used, as Windows hands it to a screen reader.
function Get-Controls($Window) {
  foreach ($part in $Window.FindAll('Descendants', [System.Windows.Automation.Condition]::TrueCondition)) {
    try { $now = $part.Current } catch { continue }
    if ($now.ControlType -in $kinds -and -not $now.IsOffscreen) {
      [pscustomobject]@{ Kind = $now.ControlType.ProgrammaticName -replace '^ControlType\.'; Name = $now.Name; State = (Get-State $part); Id = $now.AutomationId; Class = $now.ClassName; Part = $part }
    }
  }
}
function Test-Page([string]$Name) {
  $controls = @(Get-Controls $window)
  $controls | Format-Table Kind, State, Name, Id -AutoSize | Out-String -Width 160 | Set-Content "$Out/controls-$Name.txt"
  $silent = @($controls | Where-Object { -not $_.Name.Trim() })
  Check "$Name`: a screen reader finds controls" ($controls.Count -gt 1) "$($controls.Count)"
  Check "$Name`: every control has a name" ($silent.Count -eq 0) (($silent | ForEach-Object { "$($_.Kind) $($_.Id) $($_.Class)" }) -join ', ')
}

New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path

# 1. Install.
gh release download -R $Repo -p '*-setup.exe' -D "$env:RUNNER_TEMP/setup"
$setup = Get-ChildItem "$env:RUNNER_TEMP/setup/*-setup.exe" | Select-Object -First 1
$run = Start-Process $setup.FullName '/S' -PassThru
$ended = $run.WaitForExit(240000)
Check 'the installer ends well' ($ended -and $run.ExitCode -eq 0) "$($setup.Name) exit $($run.ExitCode)"
$null = Wait-Until { Get-Listing } 20
$listing = Get-Listing
Check 'Windows lists it among its programs' ($null -ne $listing) "$($listing.DisplayName) $($listing.DisplayVersion)"
$folder = ($listing.InstallLocation ?? '').Trim('"')
Check 'the program is there' (Test-Path "$folder/$Exe") $folder

# Cast draws with OpenGL, which a computer without a graphics card has only in software.
if ($Product -eq 'CastNoah') {
  gh release download -R pal1000/mesa-dist-win -p 'mesa3d-*-release-msvc.7z' -D "$env:RUNNER_TEMP/mesa"
  7z x -y "-o$env:RUNNER_TEMP/mesa" (Get-ChildItem "$env:RUNNER_TEMP/mesa/*.7z")[0].FullName 'x64/*' | Out-Null
  Copy-Item "$env:RUNNER_TEMP/mesa/x64/opengl32.dll", "$env:RUNNER_TEMP/mesa/x64/libgallium_wgl.dll" $folder
  $env:GALLIUM_DRIVER = 'llvmpipe'
}

# 2. Open it. The installer may have done so, and a program with an icon beside the clock starts quietly.
$program = Start-Process "$folder/$Exe" -PassThru
$name = [IO.Path]::GetFileNameWithoutExtension($Exe)
function Get-Window { [Win]::WindowOf([int[]]@((Get-Process $name -ErrorAction SilentlyContinue).Id)) }
$there = Wait-Until { (Get-Window) -ne [IntPtr]::Zero } 40
Check 'its window opens' $there
if (-not $there) { Save-Screen 'no-window'; exit 1 }
Start-Sleep 6
$handle = Get-Window
[void][Win]::ShowWindow($handle, 9); [void][Win]::SetForegroundWindow($handle)

# 3. The screen reader, whose words go to a file in place of the loudspeaker.
$nvda = "$env:RUNNER_TEMP/nvda"
gh release download -R nvaccess/nvda -p 'nvda_2*.exe' -D "$env:RUNNER_TEMP/nvda-setup"
Start-Process (Get-ChildItem "$env:RUNNER_TEMP/nvda-setup/*.exe")[0].FullName "--create-portable-silent --portable-path=$nvda --minimal" -Wait
New-Item -ItemType Directory -Force "$nvda/userConfig" | Out-Null
"[general]`n`tshowWelcomeDialogAtStartup = False`n[update]`n`tautoCheck = False`n`tstartupNotification = False`n[speech]`n`tsynth = silence" | Set-Content "$nvda/userConfig/nvda.ini"
Start-Process "$nvda/nvda.exe" "--minimal --log-level=12 --log-file=$Out/nvda.log"
$reads = Wait-Until { (Test-Path "$Out/nvda.log") -and (Select-String 'NVDA initialized' "$Out/nvda.log" -Quiet) } 60
Check 'the screen reader starts' $reads
[void][Win]::SetForegroundWindow($handle); Start-Sleep 4
Check 'the window is in front' ([Win]::GetForegroundWindow() -eq $handle)
foreach ($n in 1..25) { [Win]::Press(9); Start-Sleep -Milliseconds 450 }
Save-Screen 'tabbed'
$said = @(Get-Content "$Out/nvda.log" | Where-Object { $_ -like 'Speaking *' })
$said | Set-Content "$Out/said.txt"
Check 'the screen reader reads it out' ($said.Count -gt 5) "$($said.Count) lines"

$window = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
Test-Page 'front'
Save-Screen 'front'

# 4. A contrast theme, while the program is open.
Check 'the contrast theme is on' ([Win]::SetContrast($true))
Start-Sleep 6; [void][Win]::SetForegroundWindow($handle); Start-Sleep 1
Save-Screen 'front-contrast'
$settings = Get-Controls $window | Where-Object { $_.Kind -eq 'Button' -and $_.Name -match '^(Settings|ตั้งค่า|การตั้งค่า)' } | Select-Object -First 1
if ($settings) {
  # A button of a web page is invoked, one that stays down is toggled.
  $way = foreach ($pattern in $settings.Part.GetSupportedPatterns()) { if ($pattern.ProgrammaticName -match 'Invoke|Toggle') { $pattern; break } }
  $press = $settings.Part.GetCurrentPattern($way)
  if ($way.ProgrammaticName -match 'Invoke') { $press.Invoke() } else { $press.Toggle() }
  Start-Sleep 3
  Test-Page 'settings'
  Save-Screen 'settings-contrast'
  [void][Win]::SetContrast($false); Start-Sleep 5; [void][Win]::SetForegroundWindow($handle); Start-Sleep 1
  Save-Screen 'settings'
} else { Check 'the settings are found by their name' $false }
Check 'it is still open after all this' ($null -ne (Get-Process $name -ErrorAction SilentlyContinue))

# 5. Remove it.
Get-Process nvda -ErrorAction SilentlyContinue | Stop-Process -Force
Get-Process $name -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep 2
Start-Process "$folder/uninstall.exe" '/S'
$gone = Wait-Until { -not (Test-Path "$folder/$Exe") -and -not (Get-Listing) } 60
Check 'it is removed again' $gone ((Get-ChildItem $folder -ErrorAction SilentlyContinue).Name -join ', ')

"$Product`: $($script:failed) failed"
exit ($script:failed ? 1 : 0)
