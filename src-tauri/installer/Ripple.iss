; Ripple 观澜 Windows 安装程序（Inno Setup 7）
; 图像资源见同目录 assets/，版本由构建脚本通过 /DAppVersion 传入。

#ifndef AppVersion
  #define AppVersion "1.0.0"
#endif

[Setup]
AppId={{8D4C2B6A-5E7F-4A1B-9C3D-6F2E8A1B4C7D}
AppName=Ripple 观澜
AppVersion={#AppVersion}
AppVerName=Ripple 观澜 {#AppVersion}
AppPublisher=Ripple 观澜
AppPublisherURL=https://github.com/MQGXG/Ripple
AppSupportURL=https://github.com/MQGXG/Ripple
AppUpdatesURL=https://github.com/MQGXG/Ripple
AppCopyright=Copyright (C) 2026 Ripple 观澜
VersionInfoVersion={#AppVersion}
VersionInfoProductName=Ripple 观澜
VersionInfoCompany=Ripple 观澜
VersionInfoDescription=Ripple 观澜 安装程序
DefaultDirName={localappdata}\Programs\Ripple
DefaultGroupName=Ripple 观澜
DisableProgramGroupPage=yes
DisableWelcomePage=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputDir=..\..\build\installer
OutputBaseFilename=Ripple_{#AppVersion}_x64-setup
SetupIconFile=..\icons\icon.ico
UninstallDisplayIcon={app}\ripple.exe
UninstallDisplayName=Ripple 观澜
LicenseFile=..\LICENSE
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern stellar excludelightcontrols hidebevels
WizardSizePercent=130
WizardImageFile=assets\wizard-side.png
WizardSmallImageFile=assets\wizard-small.png
WizardBackImageFile=assets\wizard-back.png
WizardBackColor=#1f2328
WizardImageStretch=yes
WizardResizable=no
CloseApplications=yes
ShowLanguageDialog=no

[Languages]
Name: "chinesesimplified"; MessagesFile: "compiler:Languages\ChineseSimplified.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\ripple.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Ripple 观澜"; Filename: "{app}\ripple.exe"
Name: "{autodesktop}\Ripple 观澜"; Filename: "{app}\ripple.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\ripple.exe"; Description: "{cm:LaunchProgram,Ripple 观澜}"; Flags: nowait postinstall skipifsilent

[Code]
function IsWebView2Installed: Boolean;
var
  Version: String;
begin
  Result := False;
  if RegQueryStringValue(HKLM, 'SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}', 'pv', Version) and (Version <> '0.0.0.0') then
    Result := True
  else if RegQueryStringValue(HKLM, 'SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}', 'pv', Version) and (Version <> '0.0.0.0') then
    Result := True
  else if RegQueryStringValue(HKCU, 'SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}', 'pv', Version) and (Version <> '0.0.0.0') then
    Result := True;
end;

procedure InitializeWizard;
begin
  WizardForm.WelcomeLabel1.Caption := 'Ripple 观澜';
  WizardForm.WelcomeLabel1.Font.Size := 22;
  WizardForm.WelcomeLabel2.Caption := '观其澜，起于微。' + #13#10 +
    '阅读观澜，落笔生澜。' + #13#10#13#10 +
    '即将在这台电脑上安装 Ripple 观澜 {#AppVersion}。';
  WizardForm.WelcomeLabel2.Font.Size := 12;
  { excludelightcontrols 下协议页单选按钮与准备安装摘要保留原生浅色控件，显式适配深色水墨背景 }
  WizardForm.LicenseAcceptedRadio.Font.Color := clWhite;
  WizardForm.LicenseNotAcceptedRadio.Font.Color := clWhite;
  WizardForm.ReadyMemo.Color := $28231F;
  WizardForm.ReadyMemo.Font.Color := clWhite;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  { 完成页文案会被 Inno Setup 在进入页面时重置，需在页面切换后覆盖 }
  if CurPageID = wpFinished then
  begin
    WizardForm.FinishedHeadingLabel.Caption := 'Ripple 观澜 安装完成';
    WizardForm.FinishedLabel.Caption := '观其澜，起于微。' + #13#10 +
      'Ripple 观澜 {#AppVersion} 已安装完成。可以从开始菜单或桌面快捷方式启动。';
  end;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
var
  ErrorCode: Integer;
begin
  Result := True;
  if (CurPageID = wpReady) and (not IsWebView2Installed) then
  begin
    if MsgBox(
      '未检测到 Microsoft Edge WebView2 Runtime。' + #13#10 +
      'Ripple 观澜 需要它才能显示界面。' + #13#10#13#10 +
      '是否打开微软官方下载页面？安装完成后可继续安装本应用。',
      mbConfirmation, MB_YESNO) = IDYES then
      ShellExec('open', 'https://developer.microsoft.com/microsoft-edge/webview2/', '', '', SW_SHOW, ewNoWait, ErrorCode);
  end;
end;
