# Antivirus false positives / Falsos positivos de antivírus

## English

ExImg is an unsigned, open-source Rust GUI program. Unsigned executables
with little download history are sometimes flagged by antivirus heuristics
or by Windows SmartScreen ("Windows protected your PC"). ExImg contains no
packer, no network code and no keyboard hooks.

What ExImg does that a scanner may look at, and why:

- **One global hotkey** (default Ctrl+Alt+P, toggles click-through) through
  the documented `RegisterHotKey` API. It is *not* a keyboard hook
  (`SetWindowsHookEx` / `WH_KEYBOARD_LL` are never used).
- **Alt key state** read with `GetAsyncKeyState(VK_MENU)` only while the
  window is pinned and the "Alt override" is on, so holding Alt makes the
  click-through window interactive again. Only the Alt key is read.

What the build does to reduce false positives:

- Full VERSIONINFO (company, product, original filename, copyright).
- Embedded manifest (`asInvoker`, no elevation, Windows 10/11, PerMonitorV2).
- No UPX or other packers, ever. Debug info stripped but symbols kept.
- Every release publishes `SHA256SUMS.txt` and GitHub build-provenance
  attestations.

### Verify a download

```powershell
Get-FileHash -Algorithm SHA256 .\eximg.exe
```

Compare with the line in `SHA256SUMS.txt` from the same release. With the
GitHub CLI: `gh attestation verify eximg.exe --repo NetoTTT/eximg`.

### Report a false positive (do this for every release)

1. **Microsoft Defender:** https://www.microsoft.com/en-us/wdsi/filesubmission
   - choose "Software developer", then "Incorrectly detected";
   - attach the exe (or the zip) and give the GitHub repo and release URL.
2. **VirusTotal:** upload the file at https://www.virustotal.com, then for each
   vendor that flags it use that vendor's false-positive form or email
   (Avast/AVG, Bitdefender, ESET, Kaspersky, Symantec/Norton, Trend Micro,
   McAfee, Sophos...), including the detection name and the SHA256.
3. Keep the publisher name ("NetoTTT") identical everywhere. SmartScreen
   reputation builds up over time and downloads.

Free code signing for open-source projects is available from
[SignPath.io](https://signpath.org), an alternative to paid certificates.

## Português

O ExImg é um programa Rust de código aberto e sem assinatura digital.
Executáveis sem assinatura e com poucos downloads às vezes são marcados
por heurísticas de antivírus ou pelo SmartScreen do Windows ("O Windows
protegeu o computador"). O ExImg não tem compactador, não acessa a rede e
não instala ganchos de teclado.

O que um antivírus pode notar, e por quê:

- **Um atalho global** (padrão Ctrl+Alt+P, liga o clique-através) pela API
  documentada `RegisterHotKey`. Isso *não* é um gancho de teclado
  (`SetWindowsHookEx` / `WH_KEYBOARD_LL` nunca são usados).
- **Estado da tecla Alt**, lido com `GetAsyncKeyState(VK_MENU)` só quando a
  janela está fixada e a opção "Alt" está ligada, para que segurar Alt torne
  a janela clicável de novo. Só a tecla Alt é lida.

O que o build faz para reduzir falsos positivos:

- VERSIONINFO completo (empresa, produto, nome original, copyright).
- Manifesto embutido (`asInvoker`, sem elevação, Windows 10/11, PerMonitorV2).
- Nunca usa UPX nem outro compactador. Sem info de debug, mas com símbolos.
- Toda versão publica `SHA256SUMS.txt` e atestados de proveniência do GitHub.

### Conferir o download

```powershell
Get-FileHash -Algorithm SHA256 .\eximg.exe
```

Compare com a linha do `SHA256SUMS.txt` da mesma versão. Com o GitHub CLI:
`gh attestation verify eximg.exe --repo NetoTTT/eximg`.

### Reportar falso positivo (a cada versão)

1. **Microsoft Defender:** https://www.microsoft.com/en-us/wdsi/filesubmission
   - escolha "Software developer" e depois "Incorrectly detected";
   - anexe o exe (ou o zip) e informe o repositório e o link da versão.
2. **VirusTotal:** envie o arquivo em https://www.virustotal.com e, para cada
   fornecedor que acusar, use o formulário ou e-mail de falso positivo dele,
   informando o nome da detecção e o SHA256.
3. Use sempre o mesmo nome de publicador ("NetoTTT"). A reputação no
   SmartScreen cresce com o tempo e com os downloads.

Assinatura de código gratuita para projetos open source:
[SignPath.io](https://signpath.org).
