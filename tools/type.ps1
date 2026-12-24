# SPDX-License-Identifier: GPL-3.0-or-later
# Presses keys as a person would, but only while our own window is in front: tools/type.ps1 "0d 0d 57*2000" (key numbers of Windows in hex, * how long in ms)
# A game started with Play.cmd is left alone unless -Play is given.
param([string]$Keys, [switch]$Play)
Add-Type @'
using System; using System.Text; using System.Runtime.InteropServices;
public class K {
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassNameW(IntPtr w, StringBuilder s, int n);
[DllImport("user32.dll")] public static extern void keybd_event(byte k, byte s, uint f, UIntPtr x);
[DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr w, out int id);
public static bool Ours() { var s = new StringBuilder(64); GetClassNameW(GetForegroundWindow(), s, 64); return s.ToString() == "bb-port"; } }
'@
foreach ($k in $Keys.Split(' ')) {
  if (-not [K]::Ours()) { 'our window is not in front; nothing pressed'; exit 1 }
  $id = 0; [void][K]::GetWindowThreadProcessId([K]::GetForegroundWindow(), [ref]$id)
  if ((Get-Process -Id $id).Path -like '*\play\*' -and -not $Play) { 'somebody plays; left alone'; exit 1 }
  $n, $ms = $k.Split('*'); $v = [Convert]::ToByte($n, 16); if (-not $ms) { $ms = 120 }
  [K]::keybd_event($v, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds ([int]$ms); [K]::keybd_event($v, 0, 2, [UIntPtr]::Zero); Start-Sleep -Milliseconds 900
}
'pressed'
