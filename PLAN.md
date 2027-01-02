# Linear Clone 검증 계획 및 체크리스트

## 목적과 전제

- **검증 대상**: `NecrassRs` (workspace `0.5.4` 기준) + `solid-relay` PR #88 (Solid 2.0.0 지원)
- **도메인**: 멀티테넌트 팀 이슈 트래커 (Workspace, Project, Issue, Timeline, Label, 실시간 보드)
- **데이터베이스**: PostgreSQL (Podman 로컬 컨테이너 + `sqlx` 연결)
- **핵심 목표**: 완성된 클론 앱 제작을 하면서 실제 GraphQL 프로덕트를 만들면서 **두 라이브러리의 결함, 설계 공백, DX 마찰을 의도적으로 드러내고 재현 가능한 근거로 기록**하는 것
- **상태 표기**:
  - `[ ]` 미실행
  - `[x]` 통과 (예상대로 동작)
  - `[!]` 결함·제약·DX 마찰 발견 (하단 개선점 로그에 기록)
- **로그 ID 규칙**:
  - `nr-###`: `NecrassRs`
  - `rd-###`: `Reed`
  - `sr-###`: `solid-relay`
  - `s2-###`: `Solid 2.0` (`@solidjs/*`, `filesystem-routing` 등)

---

## Linear Clone 구현 로드맵 (기능 중심 진행 순서)

각 Phase는 **실제 Linear 클론 화면과 백엔드 기능을 구현**하면서, 해당 기능에 맞물린 `NecrassRs`·`solid-relay` 검증 항목을 자연스럽게 소화하는 순서로 진행합니다.

| Phase | 만들 Linear 기능·화면 | 핵심 백엔드/프론트 산출물 | 함께 검증되는 라이브러리 영역 |
| --- | --- | --- | --- |
| **Phase 0** (완료) | 환경 스모크 (`/users` 임시 폼) | Axum `5100` + CORS + Vite 프록시 + SSR 인증 전달 | 빌드, Relay Compiler, CORS, `Accept` 협상 |
| **Phase 1** | 워크스페이스·프로젝트·이슈 목록/상세 MVP | PostgreSQL(Podman) + `sqlx` 시드, `Node`/`Connection` 스키마, `/w/:slug/issues`, `/w/:slug/issues/:id` | `GlobalId`, 커서 페이지네이션, SSR/Hydration/Preload |
| **Phase 2** | 멤버 권한 제어 + 이슈 생성/수정 모달 | `@requireWorkspaceMember`/`@hasRole`, `InputDirective`, `@oneOf` 조회, 부분 실패 UI | HTTP 294 Partial Success, 입력 검증·에러 매핑 |
| **Phase 3** | 필터/검색, 칸반 보드, 댓글·타임라인 | 상태 변경·라벨·댓글 Mutation, 프로젝트별 이슈 보드, `TimelineItem` Union | 변수 변경 Pending, 낙관적 업데이트, DataLoader, Reed 한도 |
| **Phase 4** | 실시간 보드·이슈 업데이트 | WS 또는 SSE Subscription 어댑터, `createSubscription`, 권한 회수 처리 | `necrassrs::subscribe`, 스트림 cleanup, 구독 에러 격리 |
| **Phase 5** | 대규모 리팩터링, 첨부파일, 관측성 | `src/resolvers/*.rs` 분리, 파일 업로드 경계, `tracing` 계측 | `necrassrs-build` 동기화, Persisted Queries/`@defer` 공백 |

---

## Phase 0. 환경 및 초기 통합 스모크 테스트

- [x] Solid 2.0 + `@solidjs/vite-plugin` start mode + `solid-relay` PR #88 브랜치 빌드 및 Relay Compiler 파이프라인 연결
- [x] `necrassrs-axum` 서버 부팅, 인증 쿠키/헤더 전달, CORS, GraphiQL 동작 확인
  - [x] necrassrs-axum 서버 부팅 확인
  - [x] GraphiQL 동작 확인
  - [x] 인증 쿠키/헤더 전달 확인 (직접 요청 및 SSR `getRequestEvent()` 전달·요청 격리)
  - [x] CORS 동작 확인 (`OPTIONS` preflight 허용/차단 및 `credentials: include`)
- [x] SSR 서버-투-서버 fetch와 브라우저 fetch의 `Accept` 헤더(`application/graphql-response+json` vs `application/json`) 협상 일치 확인
- [x] Relay Compiler가 생성한 쿼리 문서가 Reed 파서/검증기(`ExecutionOptions` 기본값)를 무리 없이 통과하는지 확인

---

## Phase 1. Relay 기본 계약 & Solid 2.0 SSR / Hydration

### 1.0 구현할 Linear 기능 (MVP 골격)
- [x] Podman 기반 로컬 PostgreSQL 구성(컨테이너/compose + 마이그레이션·시드) 및 백엔드 `sqlx` 커넥션 풀 연결
- [ ] 임시 `/users` 스모크 화면을 정리하고 도메인 스키마(`Workspace`, `Project`, `Issue`, `User`, `Label`) 및 시드 데이터 저장소 구축
- [ ] 워크스페이스 선택·사이드바 레이아웃(`/w/:slug`) 및 데모 로그인(쿠키 세션 전환) 구현
- [ ] 이슈 목록 페이지(`/w/:slug/issues`): 커서 기반 앞/뒤 페이지네이션 UI 구현
- [ ] 이슈 상세 페이지(`/w/:slug/issues/:id`): 링크 hover preload + SSR 직렬화 렌더링 구현

### 1.1 Global Object Identification (`Node`, `node`, `nodes`)
- [ ] `GlobalId` 인코딩/디코딩: `local_id`에 `:`가 포함된 경우, 잘못된 포맷/알 수 없는 타입명 입력 시 에러 응답 검증
- [ ] `nodes(ids:)`에 존재하지 않는 ID와 권한 없는 ID가 섞여 들어올 때 부분 `null` 반환 및 에러 path 정확도 검증

### 1.2 커서 페이지네이션 (`createPaginationFragment` + `necrassrs::relay`)
- [ ] Forward(`first`/`after`), Backward(`last`/`before`), 빈 목록, `first: 0`, 음수 인자 거부(Relay §4.4) 검증
- [ ] 혼합 방향 인자(`first`+`last`, `after`+`before`, `first`+`before`, `last`+`after`) 거부 동작 검증
- [ ] `Connection::from_keyset`의 역방향 정렬 복원(Relay §4.3) 및 `PageInfo`(`hasPreviousPage`, `hasNextPage`, `startCursor`, `endCursor`) 경계값 검증
- [ ] `IssueConnection`에 `totalCount` 같은 앱 필드를 추가했을 때 `build.rs`의 `relay_connections` opt-in을 포기해야 하는 비용과 보일러플레이트 측정

### 1.3 SSR, Hydration, Query Preloading
- [ ] `createLazyLoadQuery`: SSR 응답 직렬화 후 클라이언트 hydration에서 중복 네트워크 요청 없이 Relay store replay 되는지 검증
- [ ] `createQueryLoader` + `createPreloadedQuery`: `Loading` 경계 배치(`Show` 안팎)에 따른 첫 로드 fallback 및 held reference 동작 검증
- [ ] SSR 중 네트워크 실패 또는 GraphQL 요청 에러(400/422) 발생 시 `markSafeError` 유무에 따른 에러 메시지 마스킹과 `Errored` 경계 자동 복구 검증

---

## Phase 2. HTTP 294, 권한 정책(Directives), 부분 실패(Partial Data)

### 2.0 구현할 Linear 기능 (권한 & 이슈 작성)
- [ ] 워크스페이스 멤버/역할(`ADMIN`, `MEMBER`, `GUEST`) 모델과 비공개 필드(예: 관리자 전용 메타/내부 메모) 추가
- [ ] 이슈 생성·수정 폼 모달(제목/설명/우선순위 검증) 및 키(`ENG-12`)/ID 조회(`@oneOf`) 구현
- [ ] 일부 필드 권한 거부 시에도 나머지 이슈 정보를 보여주는 부분 실패 UI와 에러 복구 흐름 구현

### 2.1 HTTP 294 Partial Success 실전 호환성 (핵심 위험 구역)
- [ ] `@requireWorkspaceMember`, `@hasRole` 같은 `FieldDirective`로 일부 필드만 거부해 **HTTP 294 + `{ data, errors }`** 응답 유발
- [ ] `solid-relay` network layer, Vite/SSR 프록시, fetch wrapper가 HTTP 294를 정상 2xx로 처리해 부분 데이터를 렌더링하는지, 아니면 에러로 던져 `Errored` 경계로 떨어뜨리는지 검증
- [ ] Non-null 전파로 **`data: null` + HTTP 294**가 반환될 때 클라이언트 상태, 캐시 오염 여부, 에러 UI 복구 검증

### 2.2 `InputDirective` & `@oneOf` 입력 검증
- [ ] `@oneOf` 입력(예: `IssueLookup @oneOf { id, key }`)에 0개 또는 2개 필드를 보냈을 때 422 응답 및 클라이언트 폼 에러 매핑 검증
- [ ] 중첩 Input Object / 리스트 내부 `InputDirective`(문자열 trim, 길이 제한, DB 중복 체크) 실행 순서와 에러 path 정확도 검증

---

## Phase 3. 전환(Transition), 낙관적 업데이트, Reconcile, 배칭

### 3.0 구현할 Linear 기능 (필터·칸반·댓글·타임라인)
- [ ] 이슈 목록 필터(상태·담당자·라벨)·정렬·검색 바 구현
- [ ] 칸반 보드 상태 이동, 라벨 토글, 댓글 작성/삭제 Mutation 및 낙관적 UI 반영
- [ ] 프로젝트별 이슈 요약 뷰(`/w/:slug/projects`)에 `DataLoader` 배칭 적용
- [ ] 이슈 상세 하단 활동 타임라인(`Comment | StatusChanged | Assigned`) 구현

### 3.1 변수 변경과 Pending 의미론 (`solid-relay` PR #88)
- [ ] 이슈 목록 필터/정렬/검색 변수 변경 시 이전 목록을 유지한 채 `data.pending`이 `true`로 남고 완료 후 교체되는지 검증
- [ ] `loadNext` 요청 진행 중 `refetch` 호출 시 이전 `loadNext`가 즉시 취소되는지 확인
- [ ] 위 상황에서 `isLoadingNext`가 `refetch` settle과 함께 커밋되는 동작이 실제 UI(로딩 인디케이터, 버튼 비활성화)에 부작용을 주는지 검증

### 3.2 Optimistic Update & Projection Reconcile
- [ ] 이슈 상태 이동(칸반 드래그), 라벨 토글, 댓글 추가(`@appendEdge`), 댓글 삭제(`@deleteEdge`)에서 `createResultStore`의 `__id` 기반 reconcile이 중첩 fragment 반응성을 깨뜨리지 않는지 검증
- [ ] Mutation 실패(422 검증 에러, 294 실행 에러, 네트워크 단절) 시 낙관적 상태 롤백과 UI 일관성 검증

### 3.3 중첩 Connection `dataloader` 배칭
- [ ] `projects { issues(first: 10) { edges { node { assignee { ... } labels { ... } } } } }`에서 실행 SQL 쿼리 수 실측(N+1 부재 검증)
- [ ] `(parent_id, Direction)` 키 배칭 시 일부 부모만 실패할 때 `Result<Connection<T>, String>` 부분 에러 전파 검증
- [ ] 서로 다른 권한의 사용자가 동시 요청할 때 per-request `Context`의 `Loader` 캐시가 완전히 격리되는지 검증

### 3.4 다형성(Interface / Union) & Reed 실행/검증 한도
- [ ] `TimelineItem` Union/Interface(`Comment | StatusChanged | Assigned`)에 여러 컴포넌트의 fragment spread를 조합해 렌더링 검증
- [ ] 화면이 복잡해질 때 Reed의 `validation work limit`(기본 2,048 또는 노드 수 x 8), `field_limit`(50,000), `argument_work_limit`(64 MiB)에 걸리는지 확인하고, 걸렸을 때 에러 메시지가 디버깅 가능한지 평가

---

## Phase 4. 실시간 Subscription & Transport 경계

### 4.0 구현할 Linear 기능 (실시간 협업)
- [ ] 백엔드에 WS(`graphql-transport-ws`) 또는 SSE 어댑터 구현 및 이슈 변경/댓글 이벤트 브로드캐스트 연결
- [ ] 칸반 보드·이슈 상세 화면에 실시간 업데이트 구독 연결 및 멤버 추방 시 차단 처리

### 4.1 Transport 어댑터 부재 마찰 검증
- [ ] `necrassrs-axum`에 미구현된 `graphql-transport-ws`(#31) 또는 SSE(#32) 어댑터를 앱에서 직접 구현해 `necrassrs::subscribe`와 `solid-relay`의 `createSubscription` 연결
- [ ] 브라우저 탭 종료, 라우트 이동, 컴포넌트 언마운트(`onSettled` cleanup) 시 서버 `ResponseStream`이 즉시 drop되고 외부 producer가 정리되는지 검증

### 4.2 구독 중 권한 변경 & 에러 격리
- [ ] `FieldDirective`가 구독의 개별 이벤트가 아니라 source stream 생성 시점에만 실행되는 제약 하에서, 구독 도중 워크스페이스에서 추방된 사용자의 후속 이벤트를 차단하는 방식 설계 및 한계 기록
- [ ] `SourceEvent::FieldError`(구독 유지)와 `SourceEvent::SourceError`(구독 종료) 발생 시 `solid-relay` UI 및 재연결 동작 검증

---

## Phase 5. 스키마 진화, DX, 프로덕트 공백 평가

### 5.0 구현할 Linear 기능 (확장·운영 정리)
- [ ] 백엔드 리졸버를 `src/resolvers/*.rs` 도메인별 모듈로 분리하고 스키마 진화 작업 수행
- [ ] 이슈 첨부파일 업로드 경로 설계·연결 및 `tracing` 스팬 계측 적용

### 5.1 대규모 SDL 동기화 (`necrassrs-build`)
- [ ] 타입 30개 이상 + `src/resolvers/*.rs` 모듈 분리 상태에서 필드 추가/삭제/리네임 시 동기화 안정성 검증
- [ ] Scalar 필드를 Object/인자 있는 필드로 변경(stored field <-> resolver field 전환) 및 `necrassrs::Stored<T>` 래핑 보존 여부 검증
- [ ] 새 리졸버 스텁이 `src/resolvers.rs`에 append된 뒤 수동으로 모듈 이동해야 하는 워크플로우의 마찰 기록

### 5.2 의도적 기능 공백 및 경계 평가
- [ ] 이슈 첨부파일 업로드(multipart vs REST/presigned URL 분리) 설계 마찰 기록
- [ ] Persisted Queries(현재 `extensions`를 받아도 실행 미지원) 부재가 프로덕션 Relay 배포에 미치는 영향 평가
- [ ] `@defer` / `@stream` 미지원으로 인해 무거운 이슈 상세/통계 쿼리에서 겪는 한계 기록

### 5.3 관측성 (Tracing / OpenTelemetry)
- [ ] `tracing` feature 활성화 상태에서 N+1 의심 구간, 294 부분 실패, 구독 취소 이벤트가 스팬으로 추적 가능한지 확인

---

## 발견된 개선점 로그

> 검증 중 `[!]`가 발생한 항목이나 참고할 DX 마찰을 레이어별 ID(`nr-###`, `rd-###`, `sr-###`, `s2-###`)로 누적 기록합니다.

| ID | Phase | 레이어 (`NecrassRs`/`Reed`/`solid-relay`/`Solid 2.0`) | 재현 조건 | 관측 동작 | 기대 동작 / 개선 제안 | 이슈 링크 |
| --- | --- | --- | --- | --- | --- | --- |
| sr-001 | Phase 0 | `solid-relay` | `solid-project`에서 버전 지정 없이 `pnpm add relay-runtime` 및 `pnpm add -D relay-compiler @types/relay-runtime` 실행 | `relay-runtime`·`relay-compiler`가 `21.0.1`로 설치되어 `solid-relay` peer 범위(`^18.1.0 \|\| ^19 \|\| ^20`) 및 `@types/relay-runtime`(`20.1.1`)와 불일치 발생 (`^20.1.1`로 정렬해 해소, 치명적 실패는 아님) | `solid-relay`의 `relay-runtime` peer 범위 v21 호환성 확인 또는 Getting Started 설치 가이드에 호환 메이저 버전(`^20`) 명시 | - |
| sr-002 | Phase 0 | `solid-relay` | `solid-relay` 스킬(`references/getting-started.md`, `fragments.md`, `pagination.md`)을 Solid 2.0(`@solidjs/vite-plugin` `start`+`ssr`) 기준으로 점검 | ① `getting-started.md:128`에 SolidStart 파일명 관례(`// src/app.tsx`), `:106`에 SSR에서 실패하는 상대 경로 `fetch("/graphql")`, `:149-155`에 깨진 웹 경로 링크(`/guide/...`) 잔존 ② `fragments.md:116,124`에 삭제된 `onMount` 및 `<Show when={user}>` 잔존 ③ `pagination.md:226,240,373`에 Solid 1.x 1인자 `createEffect`·`onCleanup` 잔존 | 스킬 예제를 Solid 2.0 기준(`src/App.tsx`, `onSettled`, `<Show when={user()}>`, 2인자 `createEffect`), SSR 절대 URL 분기, 스킬 내부 상대 링크(`./*.md`)로 일괄 갱신 | - |
| s2-001 | Phase 0 | `Solid 2.0` / `solid-relay` | `filesystem-routing`(`src/routes`) 환경에서 `relay.config.json`에 `artifactDirectory` 없이 `src/routes/users.tsx`에 Relay 쿼리 작성 후 `vite` 실행 | `src/routes/__generated__/usersHelloQuery.graphql.ts`의 `export default`를 `filesystem-routing`이 `/__generated__/usersHelloQuery.graphql` 페이지 라우트로 오인해 `file-routes.d.ts`에 등록함 (`artifactDirectory: "./src/__generated__"`로 분리해 해소) | `filesystem-routing`과 병용 시 `artifactDirectory`를 `src/routes` 바깥으로 지정하도록 설정 가이드 보강 | - |
| nr-001 | Phase 0 | `NecrassRs` | `Accept: application/json`으로 검증 에러 쿼리(`{ unknownField }`) 전송 | 정상 응답(`200`)은 `content-type: application/json`이나, 검증 에러(`422`)에서는 `content-type: application/graphql-response+json` 반환 | 의도된 GraphQL-over-HTTP 동작인지 확인 및 클라이언트 파서 호환성 참고 기록 | #170 |
| nr-002 | Phase 1 | `NecrassRs` | `src/resolvers/*.rs` 서브모듈로 다른 Object 타입을 반환하는 리졸버(`Issue::project`, `Workspace::projects` 등)를 옮기고 `type Output = Option<super::Project>;` 작성 후 `cargo check` 실행 | `necrassrs-build` 동기화가 서브모듈 내부의 `type Output`을 `self::Project`로 강제 덮어써 `E0425: cannot find type Project in module self` 컴파일 에러 발생 (`use super::{...};` 추가로 임시 우회) | 서브모듈 깊이와 무관하게 반환 Object 경로를 `crate::resolvers::<Type>`으로 생성·동기화하도록 `necrassrs-build` 수정 | #171 |
