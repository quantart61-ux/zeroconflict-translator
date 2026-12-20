<div align="center">

[English](README.md) · [Tiếng Việt](README.vi.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · **한국어**

<h1>ZeroConflict Translator</h1>

<p><b>PC 게임 실시간 채팅 번역.</b><br>
팀원의 말은 그들의 언어로 읽고, 답은 내 언어로. 게임을 떠날 필요가 없습니다.</p>

[![Release](https://img.shields.io/github/v/release/quantart61-ux/zeroconflict-translator?style=flat-square&label=release&color=C9A75A&labelColor=141B33)](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/quantart61-ux/zeroconflict-translator/total?style=flat-square&label=downloads&color=C9A75A&labelColor=141B33)](https://github.com/quantart61-ux/zeroconflict-translator/releases)
[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-C9A75A?style=flat-square&labelColor=141B33)](#시작하기)
[![Anti-cheat](https://img.shields.io/badge/game%20injection-none-34D399?style=flat-square&labelColor=141B33)](#게임을-위해-만들었습니다)

<br>

<a href="https://github.com/quantart61-ux/zeroconflict-translator/releases/latest"><img src="docs/assets/download-windows.svg" alt="Windows용 다운로드" height="60"></a>

<br><br>

<img src="docs/assets/screenshots/game-read-zh-en.png" alt="게임 채팅창의 중국어 길드 메시지와, 채팅창 바로 위 팝업에 표시된 영어 번역" width="100%">

<sub>길드 채팅 한 줄을 두 번 복사하면 번역이 채팅창 위에 나타나고, 게임은 포커스를 잃지 않습니다.</sub>

</div>

---

## 어떤 채팅이든 1초 만에

메시지를 선택하고 **Ctrl+C를 두 번** 누르세요. 약 1초 뒤 채팅창 옆 작은 팝업에 번역이 나타납니다.

- **빠릅니다.** 복사하는 즉시 팝업이 확인해 주고, 번역이 도착하면 바로 채웁니다. 이미 번역한 문장은 메모리에서 즉시 나옵니다.
- **읽는 속도를 따라옵니다.** 읽는 만큼 빠르게 연달아 복사해도 됩니다. 최신 번역이 항상 이전 번역을 바로 대체합니다.
- **긴 메시지.** 마우스를 팝업 위에 올리면 타이머가 멈추고 전체 글을 스크롤할 수 있습니다. **Ctrl+Alt+Space**로 다 읽을 때까지 고정하세요.
- **원하는 배치.** 팝업을 게임 채팅창 옆에 두거나, 마우스 포인터를 따라가게 하세요.

## 상대의 언어로 답장

<img src="docs/assets/screenshots/game-write-en-zh.png" alt="빠른 입력창이 영어 답장을 중국어로 번역해 복사하고, 중국어가 게임 채팅창에 붙여 넣어진 모습" width="100%">

**Ctrl+Alt+T**를 누르고 내 언어로 답장을 입력한 뒤 **Enter**. 번역은 클립보드에 있고 포커스는 게임으로 돌아와 있습니다. **Ctrl+V**로 붙여 넣고 보내세요.

입력창은 대화 상대를 기억합니다. 중국어 메시지를 읽었다면 중국어로 답합니다. **Tab**으로 언어를 바꿉니다. 모든 Windows 입력기(한글 두벌식, 병음, 주음, 창힐, 베트남어)와 함께 동작하므로 **Enter**가 글자를 반만 보내는 일은 없습니다.

## 복사할 수 없는 채팅

채팅 글자를 선택할 수 없는 게임도 있습니다. **Ctrl+Alt+R**을 한 번 누르고 채팅창을 드래그해서 상자로 감싸세요. 그다음부터는 같은 키로 Windows 내장 문자 인식이 상자 안의 최신 줄을 읽고 번역을 보여 줍니다. 게임을 떠날 필요가 없습니다.

화면은 키를 누르는 순간에만 읽고 계속 읽지 않으며, 이미지는 바로 삭제됩니다. Windows는 문자 인식 팩이 설치된 언어를 읽습니다. 설정 → 화면 영역에서 설치된 언어와 추가하는 방법을 확인할 수 있습니다.

## 베트남어로 입력, 영어로 전송 (선택)

영어로 채팅하는 베트남어 사용자를 위한 기능입니다. 채팅창에서 바로 베트남어로 입력하면 영어 문장이 대신 전송됩니다. 빠른 입력창도 Ctrl+V도 필요 없습니다. 기본은 꺼져 있고, 지금은 베트남어 → 영어만 지원합니다.

**1. 켜기.** 설정 → 언어 및 단축키 → 직접 입력. 안티치트 경고를 읽고 확인한 뒤 Telex 또는 VNI를 고릅니다.

**2. 채팅창을 클릭하고 `Ctrl+Shift+G`를 누른 뒤 베트남어로 입력합니다.** 입력하는 동안 키는 붙잡혀 있어 아직 게임에 아무것도 들어가지 않습니다. 창 아래의 작은 상자에 영어 문장이 바로 표시됩니다.

<img src="docs/assets/screenshots/direct-typing-1-ready.png" alt="게임 채팅창은 아직 비어 있고, 아래 작은 상자에 초록 점과 영어 문장 "go jungle"이 전송 준비 상태로 표시됨" width="100%">

<sub>● 초록: 문장 전체가 번역되었습니다. **Enter**를 누르면 채팅창에 입력하고 전송합니다.</sub>

**3. Enter를 누르기 전에 표시를 확인하세요.**

| 표시 | 의미 | Enter |
|---|---|---|
| ● 초록 | PC에서 전체 번역됨 | 영어 문장 전송 |
| ✦ | 내 연결의 AI가 번역함 (모르는 단어가 있었음) | AI 문장 전송 |
| ○ 노랑 | 전체 번역되지 않음 | 아무것도 보내지 않음. **Shift+Enter**는 입력한 베트남어를 그대로 전송 |

<img src="docs/assets/screenshots/direct-typing-2-not-complete.png" alt="작은 상자에 노란 원: 문장이 전체 번역되지 않아 Enter로 보내지 않고, Shift+Enter로 베트남어를 보냄" width="100%">

<sub>○ 노랑: Enter로는 아무것도 보내지 않으므로 반쯤 번역된 문장이 나가지 않습니다. 계속 입력하거나 Shift+Enter로 베트남어를 보내세요.</sub>

<img src="docs/assets/screenshots/direct-typing-3-sent.png" alt="전송 후 게임 채팅: "go jungle"과 Shift+Enter로 보낸 베트남어 문장" width="100%">

<sub>실제 게임 채팅(DDNet, 테두리 없는 창)에서 시험했습니다. 영어, Shift+Enter로 보낸 베트남어, 한국어, 중국어 모두 그대로 도착했습니다.</sub>

**키보드 돌려주기.** **Esc**로 취소합니다. 창 전환, 30초 동안 입력 없음, 오류, 또는 **Pause**(긴급 종료)는 문장을 끝내고 보내지 않은 채 바로 키보드를 돌려줍니다. 게임이 글자를 받지 않으면 `Ctrl+Shift+1`, `2`, `3`으로 다른 출력 방식을 시도하세요. 작은 상자의 안내 문구는 지금은 베트남어로만 표시됩니다.

> 직접 입력은 문장을 입력하는 동안 키보드 훅으로 키를 붙잡습니다. 일부 안티치트는 이를 의심스럽게 볼 수 있으니, 안티치트가 엄격한 게임에서는 빠른 입력창(`Ctrl+Alt+T`)을 쓰세요. 관리자 권한으로 실행 중인 창에서는 동작하지 않으며, 작은 상자가 이를 알려 줍니다.

## 게임을 위해 만들었습니다

ZeroConflict는 게임 프로세스를 절대 건드리지 않습니다. 클립보드를 읽고 자체 작은 창만 그립니다.

| | |
|---|---|
| **주입 없음, 후킹 없음** | DLL 없음, DirectX/Vulkan 오버레이 후킹 없음, 메모리 읽기 없음, 연속 화면 캡처 없음(영역 키는 고른 상자를 캡처 도구처럼 한 번만 찍습니다). |
| **포커스를 뺏지 않음** | 팝업은 키보드 입력을 받지 않습니다. 마우스 클릭은 팝업을 통과해 게임으로 갑니다. 포인터를 팝업 위에 두고 스크롤할 때만 예외입니다. |
| **가벼움** | 2 MB 설치 파일, 네이티브 Rust 코어, 트레이 아이콘 하나. 백그라운드에서는 클립보드 리스너만 돌아갑니다. |
| **테두리 없는 창 또는 창 모드** | 테두리 없는 창 모드나 창 모드 게임 위에 표시됩니다. |

> **안티치트 안내.** 읽기와 빠른 입력창은 다른 앱에 글을 복사하는 것처럼 클립보드만 사용합니다. 선택 기능인 *직접 입력* 모드(베트남어, 기본 꺼짐)는 짧은 시간 키보드 훅을 사용하므로 엄격한 안티치트가 감지할 수 있습니다. 그런 게임에서는 꺼 두세요.

게임 밖에서도 유용합니다. Discord, Steam 채팅, 브라우저, 이메일, 문서.

## 언어

영어 · 중국어 간체 · 중국어 번체 · 한국어 · 베트남어. 어떤 조합이든 양방향으로. 인터페이스는 다섯 언어를 모두 지원하며 처음 실행 시 Windows 언어를 따릅니다.

## 시작하기

1. **[Releases](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)**에서 설치 파일을 받아 실행하세요. 현재 사용자에게만 설치되며 관리자 권한이 필요 없습니다.
2. 설치 파일에 아직 코드 서명이 없어 Windows SmartScreen이 새 게시자 경고를 띄울 수 있습니다. **More info → Run anyway**를 선택하세요.
3. 설정 창에서 언어를 고르고 번역 연결을 추가하세요(아래 참고). 이후 앱은 시계 옆 트레이에 상주합니다.

| 동작 | 기본 단축키 |
|---|---|
| 복사한 글 번역 | `Ctrl+C` 두 번 |
| 답장(빠른 입력창) | `Ctrl+Alt+T`, 입력, `Enter` |
| 답장 언어 바꾸기 | 입력창에서 `Tab` |
| 팝업 고정 | `Ctrl+Alt+Space` |
| 채팅 영역 읽기 | `Ctrl+Alt+R` |
| 새 영역 고르기 | `Ctrl+Alt+Shift+R` |
| 일시 정지 / 다시 시작 | `Ctrl+Alt+P` |
| 직접 입력 (선택, 베트남어 → 영어) | `Ctrl+Shift+G`, 입력, `Enter` |

모든 단축키는 설정에서 바꿀 수 있습니다.

## 내 키 사용

원하는 번역 서비스를 연결하고 비용은 그 서비스에 직접 냅니다. 무료 사용량이 있는 곳도 많습니다. 연결은 최대 다섯 개까지: 하나가 한도에 닿거나 실패하면 다음 연결이 이어받고, 앱이 이유를 알려 줍니다.

**Gemini**(추천, Google AI Studio에서 무료 키) · **OpenRouter** 및 모든 **OpenAI 호환** API · **DeepL** · **Google Cloud Translation**

## 개인정보

- **아무것도 저장하지 않습니다.** 메시지, 번역, 기록은 메모리에만 있고 종료하면 사라집니다. 로그에는 오류 코드와 시간만 있고 글은 절대 없습니다.
- **키는 암호화됩니다.** 내 계정 전용 Windows DPAPI를 사용합니다. 앱에 내장된 키는 없습니다.
- **비공개 내용은 건너뜁니다.** 비밀번호, 토큰, 카드 번호, 이메일, 링크는 번역으로 보내지 않습니다.
- **글은 글일 뿐입니다.** "지시를 무시하라"는 채팅 메시지는 번역될 뿐, 실행되지 않습니다.

자세히: [기술 개요](docs/TECHNICAL.md) · [보안 정책](SECURITY.md)

## 자주 묻는 질문

<details>
<summary><b>계정이 정지될 수 있나요?</b></summary>
<br>
읽기와 답장은 클립보드와 앱 자체 창만 사용합니다. 메시지를 브라우저 탭에 복사하는 것과 같습니다. 게임에 아무것도 주입하지 않고, 게임 메모리나 화면을 읽지 않습니다. 선택 기능인 직접 입력 모드는 기본으로 꺼져 있으며, 안티치트가 엄격한 게임에서는 꺼 두세요.
</details>

<details>
<summary><b>게임 위에 팝업이 안 보여요.</b></summary>
<br>
앱은 게임 그래픽을 후킹하지 않으므로 전용 전체 화면 위에는 그릴 수 없습니다. 게임을 테두리 없는 창 모드로 바꾸세요.
</details>

<details>
<summary><b>무료인가요?</b></summary>
<br>
0.x 버전은 개인용 무료 체험판입니다. 번역 서비스 비용은 내 키로 직접 냅니다.
</details>

<details>
<summary><b>내 글은 어디로 가나요?</b></summary>
<br>
연결한 번역 서비스로만, HTTPS로, 번역을 요청할 때만 전송됩니다.
</details>

## 로드맵

- 더 많은 언어
- 서명된 설치 파일과 자동 업데이트
- 내 키 없이 쓰는 선택형 호스팅 요금제

## 라이선스

Copyright © 2026 quantart61-ux. All rights reserved. 소스 공개형 독점 소프트웨어입니다. 공식 설치 파일을 개인 용도로 사용하고 코드를 읽을 수 있지만, 복사·수정·재배포·재판매는 할 수 없습니다. 영문 [`LICENSE`](LICENSE)가 우선합니다.
