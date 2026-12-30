<div align="center">

# 장단

**에이전트를 위한 절차적 신스 음악 생성기.**

숫자 하나가 완성된 곡이 되고, 에이전트가 그 곡을 글로 고칩니다.<br>
사람은 듣고, 바꿀 것을 말합니다.

[![데모: 다섯 건물이 비틀려 돌다 하나씩 멈추고 도시가 켜진다](docs/media/play.webp)](https://jangdan.midagedev.com/)

### [▶ 어떤 곡이 나오는지 웹 데모에서 단추를 눌러 보세요](https://jangdan.midagedev.com/)

[English](README.md)

</div>

---

신디사이저에 손잡이가 달린 것은 사람에게 손이 있어서입니다. 에이전트에게는 글이 있습니다.

장단은 에이전트가 다룰 수 있는 작업실입니다. 장르와 씨앗 숫자 하나로 화성, 그루브, 가락, 편곡, 음색, 믹싱을 절차적으로 짓고, 제 신스로 직접 연주합니다. 그 모두가 작은 명령 하나와 글 파일 하나 뒤에 들어 있습니다.

**샘플도, 음악 생성 모델도, 플러그인도, 인터넷도 없습니다.** 음악 이론과 발진기와 주사위뿐입니다.

Claude Code나 Codex처럼 명령을 실행하고 파일을 고칠 수 있는 에이전트에 붙여 넣으세요.

```text
https://github.com/midagedev/jangdan 에서 장단을 설치하고(skills/jangdan/SKILL.md를 따라 줘),
비 오는 날 코딩 영상에 깔 90초짜리 로파이를 만들어 줘.
```

그다음은 말로 하면 됩니다.

> *가락은 두고 코드만 더 슬프게.*<br>
> *훅 앞 두 마디는 드럼을 빼 줘.*<br>
> *드롭 앞에서 필터를 조였다가 매끄럽게 열어 줘.*<br>
> *딱 30초로, 제품이 나오는 8초에 드롭이 떨어지게.*<br>
> *베이스만 따로, 그리고 MIDI도 줘.*

## 에이전트가 다룰 수 있는 까닭

**곡이 글입니다.** 악보처럼 읽히고, 코드처럼 비교되고, git에 들어갑니다.

```text
title Winter Bus Stop
tempo 82

[2-tune 4]
chords: Bmaj9 | Bm6 | Bbm7 | Ebm9
kick:   x......x..x..... | % | % | x......x..x....o
lead:   C#5:6! C#5:2? Eb5:2~ C#5:6! | Ab4:3! Ab4:3 Ab4:6! -:4 | ...
lead.lp: 800 17000
```

**빈 종이에서 시작하지 않습니다.** `jd make lofi 9`는 완성된 곡을 씁니다. 열여섯 장르마다 화성, 그루브, 훅, 편곡, 믹싱의 규칙이 따로 있습니다. 에이전트는 부탁받은 것만 바꿉니다. 드럼은 그대로 두고 가락만 새로 짓는 데는 숫자 하나면 됩니다.

**영상에 맞춰 잘라 줍니다.** 한 줄이면 곡이 그 초에 끝나고 그 초에 떨어집니다. `bed`를 붙이면 말소리가 들어갈 자리를 비워 가락이 빠집니다.

```console
$ jd make electronica 7 song.jd && jd fit song.jd film.jd 30 drop=8
drops at 8.00 s, ends at 30.00 s, 120.0 BPM (was 121.0)
```

**제 일을 스스로 점검합니다.** 에이전트는 들을 수 없으니 엔진이 대신 알려 줍니다. 어느 마디에서 어떤 음이 부딪치는지, 어느 파트가 묻혔는지, 지키고 싶은 가락 밑에 어떤 코드가 어울리는지.

```console
$ jd chords song.jd Ebmaj9 song,twin
bright    swap Ebmaj9: Ebadd9 keep song twin           fits
wistful   swap Ebmaj9: Cm7 keep song twin              fits
tense     swap Ebmaj9: A7 keep song twin               4 clashes
```

**같은 입력은 같은 곡입니다.** 맥에서도, 리눅스에서도, 브라우저에서도 글자까지 같습니다. 고친 곳만 바뀝니다.

## 데모

[**jangdan.midagedev.com**](https://jangdan.midagedev.com/)은 이 엔진으로 만든 슬롯머신입니다. 다섯 건물은 Beat, Chords, Melody, Sound, Story입니다. 단추를 누르면 새 곡을 짓고, 도시가 꺼지고 층들이 비틀려 돌다가, 건물이 하나씩 멈출 때마다 그 소리가 들어옵니다. 켜진 창이 실제 음이고, 불꽃은 가락을 따라 터집니다.

일부러 큰 단추 하나만 두었습니다. 손잡이는 [**스튜디오**](https://jangdan.midagedev.com/disc/)에 있습니다. 장르를 고르면 곡 하나가 통째로 지어지고, 음이 건반과 드럼 패드로 떨어집니다. 건반과 패드는 직접 칠 수 있고, 트랙마다 신스, 엔벨로프, 필터, 이펙트, 오실로스코프가 있습니다. 마음에 드는 갈래만 잠그고 나머지를 다시 지을 수도 있습니다.

마음에 드는 곡이 나오면 **Download**로 WAV를 받아 마음껏 쓰거나, **Remix in Claude Code**로 바로 그 곡을 에이전트에게 넘기세요.

## 설치

맥, 리눅스, 윈도용 파일 하나이고 2MB쯤입니다.

```sh
curl -fsSL https://raw.githubusercontent.com/midagedev/jangdan/main/skills/jangdan/scripts/get.sh | sh
```

스킬을 계속 쓰려면 [`skills/jangdan`](skills/jangdan)을 `~/.claude/skills/`에 복사하세요. Rust가 있으면 `cargo install --git https://github.com/midagedev/jangdan`으로도 깔립니다. 의존성은 없습니다. 명령은 `jd`만 치면 나오고, 악보 문법은 [score.md](skills/jangdan/references/score.md)에 있습니다.

## 속

- **소리.** 아날로그식 발진기, FM, 웨이브테이블, 싱크, 허밍하는 목소리, 합성 드럼, 리버브, 딜레이, 테이프, 사이드체인, 멀티밴드 압축, 리미터. 의존성 없는 Rust 크레이트 하나이고, 브라우저에서는 500KB를 내려받아 AudioWorklet에서 돕니다.
- **증명.** 부딪치는 음 찾기, 코드 배치, 마디 채우기, 리듬 고르게 펴기, 스윙은 적어 둔 조건 안에서 형식 검증을 거쳤습니다. [무엇이 증명됐고 무엇이 아닌가](docs/proof.md). 곡이 좋은지는 증명할 수 없습니다. 그것은 듣는 사람의 몫입니다.

## 못 하는 것

- 가사를 부르지 못합니다. 허밍과 "라"까지입니다.
- 진짜 밴드처럼 들리지 않습니다. 신스로 가득한 방입니다.
- 듣지 못합니다. 에이전트는 곡을 잴 수 있지만, 귀는 사람에게 있습니다.

## 라이선스

**만든 음악은 유튜브든 게임이든 광고든 마음껏 쓰세요. 돈을 버는 일도 되고, 출처를 적지 않아도 됩니다** ([CC0](MUSIC-LICENSE.md)). 다만 같은 씨앗은 누구에게나 같은 곡이라 독점은 아닙니다.

코드는 [MIT](LICENSE)입니다. 이름, 캐릭터, 그림은 [`ASSETS-LICENSE`](ASSETS-LICENSE)를 따릅니다.
