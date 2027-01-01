(define plain-tab
  (table
   :id (car places-of-most-tabs)
   :name "로그인"
   :place "fix-login"
   :condition :running
   :status #f
   :kind #f
   :seen #f))

(define (tab-with-status status)
  (put plain-tab :status status))

(define (tab-blocked-by kind)
  (put (tab-with-status :blocked) :kind kind))

(define (tab-with-condition condition)
  (put plain-tab :condition condition))

(define (tab-with-texts tab name place-text)
  (put (put tab :name name) :place place-text))

(define tab-with-long-texts
  (tab-with-texts
   (tab-blocked-by :permission)
   "지난달의 결제 내역을 다시 맞추고 환불 요청을 하나씩 확인한 뒤 정산 보고서를 만들어 재무팀에게 보내고 답을 기다리는 일을 맡아서 하는 에이전트"
   "reconcile-the-payments-of-last-month-and-send-the-settlement-report-to-finance-1"))

(define (tab-at-place tab place)
  (put tab :id place))

(define (tabs-in-their-places tabs)
  (map tab-at-place tabs places-of-most-tabs))

(define several-tabs
  (tabs-in-their-places
   (list
    (tab-with-status :working)
    (tab-with-texts (tab-blocked-by :permission) "결제" "payment")
    (tab-with-texts (tab-with-status :done) "정산" "settle")
    (tab-with-texts (tab-with-status :idle) "배포" "deploy")
    (tab-with-texts (tab-with-condition :ended) "문서" "write-docs"))))

(define three-tabs
  (tabs-in-their-places
   (list
    plain-tab
    (put plain-tab :name "결제")
    (put plain-tab :name "정산"))))

(define most-tabs
  (map (lambda (place)
         (put (tab-at-place plain-tab place)
              :name
              (string-append "탭 " (number->string place))))
       places-of-most-tabs))

(define (id-of-second tabs)
  (get (cadr tabs) :id))

(define (view-of tabs selected appearance)
  (table
   :tabs tabs
   :selected selected
   :appearance appearance
   :first-file "~/.config/hanji/init.scm"
   :settings #f))

(define (with-open-settings view)
  (put view :settings #t))

(define folders-used-before '("~/shop" "~/work/blog" "/usr/share"))

(define folders-with-home
  (append folders-used-before (list home-folder)))

(define folder-with-a-long-path
  "~/work/reconcile-the-payments-of-last-month-and-send-the-settlement-report-to-us")

(define (on-panel child appearance)
  (column
   :background (get (look-in appearance) :color-background-panel)
   child))

(define (on-raised child appearance)
  (column
   :background (get (look-in appearance) :color-background-raised)
   child))

(define (alone-in-its-frame choice look)
  (centred-on
   (get look :color-background-raised)
   (frame-of-choices (list choice) look)))

(define-example
 "목록의 줄/상태 없음"
 :width 224
 :height (get sizes :size-row)
 (lambda (appearance)
   (row-of plain-tab #f (look-in appearance))))

(define-example
 "목록의 줄/작업 중"
 :width 224
 :height (get sizes :size-row)
 (lambda (appearance)
   (row-of (tab-with-status :working) #f (look-in appearance))))

(define-example
 "목록의 줄/쉬는 중"
 :width 224
 :height (get sizes :size-row)
 (lambda (appearance)
   (row-of (tab-with-status :idle) #f (look-in appearance))))

(define-example
 "목록의 줄/기다림"
 :width 224
 :height (get sizes :size-row)
 (lambda (appearance)
   (row-of (tab-blocked-by :permission) #f (look-in appearance))))

(define-example
 "목록의 줄/오류"
 :width 224
 :height (get sizes :size-row)
 (lambda (appearance)
   (row-of (tab-with-status :error) #f (look-in appearance))))

(define-example
 "목록의 줄/완료"
 :width 224
 :height (get sizes :size-row)
 (lambda (appearance)
   (row-of (tab-with-status :done) #f (look-in appearance))))

(define-example
 "목록의 줄/꺼짐"
 :width 224
 :height (get sizes :size-row)
 (lambda (appearance)
   (row-of (tab-with-condition :off) #f (look-in appearance))))

(define-example
 "목록의 줄/끝남"
 :width 224
 :height (get sizes :size-row)
 (lambda (appearance)
   (row-of (tab-with-condition :ended) #f (look-in appearance))))

(define-example
 "목록의 줄/보이는 탭"
 :width 224
 :height (get sizes :size-row)
 (lambda (appearance)
   (row-of plain-tab #t (look-in appearance))))

(define-example
 "목록의 줄/일하는 곳 없음"
 :width 224
 :height (get sizes :size-row)
 (lambda (appearance)
   (row-of (put plain-tab :place "") #f (look-in appearance))))

(define-example
 "목록의 줄/긴 이름"
 :width 224
 :height (get sizes :size-row)
 (lambda (appearance)
   (row-of tab-with-long-texts #f (look-in appearance))))

(define-example
 "상태의 표시/없음"
 :width 30
 :height 30
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (centred-on-panel (mark-of :unreported "" look) look))))

(define-example
 "상태의 표시/기다림"
 :width 30
 :height 30
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (centred-on-panel (mark-of :blocked "허락 필요" look) look))))

(define-example
 "상태의 표시/오류"
 :width 30
 :height 30
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (centred-on-panel (mark-of :error "오류" look) look))))

(define-example
 "상태의 표시/완료"
 :width 30
 :height 30
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (centred-on-panel (mark-of :done "완료" look) look))))

(define-example
 "상태의 표시/쉬는 중"
 :width 30
 :height 30
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (centred-on-panel (mark-of :idle "쉬는 중" look) look))))

(define-example
 "상태의 표시/작업 중"
 :width 30
 :height 30
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (centred-on-panel (mark-of :working "작업 중" look) look))))

(define-example
 "상태의 표시/꺼짐"
 :width 30
 :height 30
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (centred-on-panel (mark-of :off "꺼짐" look) look))))

(define-example
 "상태의 표시/끝남"
 :width 30
 :height 30
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (centred-on-panel (mark-of :ended "끝남" look) look))))

(define-example
 "단추/새 탭"
 :width 60
 :height 40
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (centred-on-panel
      ((button-read-as "새 탭") "새 탭" 'new-tab look)
      look))))

(define-example
 "단추/고르기"
 :width 60
 :height 40
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (centred-on-panel
      ((button-read-as "새 탭의 폴더 고르기") "고르기" 'choose-new-tab-folder look)
      look))))

(define-example
 "단추/닫기"
 :width 60
 :height 40
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (centred-on-panel
      ((button-read-as "닫기") "닫기" 'close-settings look)
      look))))

(define-example
 "목록의 단추/새 탭"
 :width 184
 :height (get sizes :size-line)
 (lambda (appearance)
   ((line-of-list "+" "새 탭" 'new-tab) #f (look-in appearance))))

(define-example
 "목록의 단추/설정"
 :width 184
 :height (get sizes :size-line)
 (lambda (appearance)
   ((line-of-list "⚙︎" "설정" 'open-settings) #f (look-in appearance))))

(define-example
 "목록의 단추/보이는 설정"
 :width 184
 :height (get sizes :size-line)
 (lambda (appearance)
   ((line-of-list "⚙︎" "설정" 'open-settings) #t (look-in appearance))))

(define-example
 "목록의 단추/키 없음"
 :width 184
 :height (get sizes :size-line)
 (lambda (appearance)
   ((line-of-list "+" "새 탭" 'choose-tab-folder) #f (look-in appearance))))

(define-example
 "작은 단추/다른 폴더"
 :width 40
 :height 40
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (centred-on-panel
      ((small-button "▾" "다른 폴더에서 새 탭 열기" 'open-folders) look)
      look))))

(define-example
 "에이전트 목록/탭 여럿"
 :width (get sizes :size-list)
 :height 480
 (lambda (appearance)
   (on-panel
    (agent-list-of
     (view-of several-tabs (id-of-second several-tabs) appearance))
    appearance)))

(define-example
 "에이전트 목록/탭 없음"
 :width (get sizes :size-list)
 :height 480
 (lambda (appearance)
   (on-panel (agent-list-of (view-of '() #f appearance)) appearance)))

(define-example
 "에이전트 목록/넘치는 목록"
 :width (get sizes :size-list)
 :height 320
 (lambda (appearance)
   (on-panel
    (agent-list-of
     (view-of most-tabs (get (car most-tabs) :id) appearance))
    appearance)))

(define-example
 "에이전트 목록/설정이 열림"
 :width (get sizes :size-list)
 :height 480
 (lambda (appearance)
   (on-panel
    (agent-list-of
     (with-open-settings
      (view-of several-tabs (id-of-second several-tabs) appearance)))
    appearance)))

(define-example
 "탭 줄/탭 셋"
 :width 480
 :height 36
 (lambda (appearance)
   (on-panel
    (tab-bar-of
     (view-of three-tabs (id-of-second three-tabs) appearance))
    appearance)))

(define-example
 "찾기 줄/빈 칸"
 :width 480
 :height 36
 (lambda (appearance)
   (find-bar-of (view-of '() #f appearance) search-without-a-text)))

(define-example
 "찾기 줄/맞은 곳"
 :width 480
 :height 36
 (lambda (appearance)
   (find-bar-of (view-of '() #f appearance) search-with-matches)))

(define-example
 "찾기 줄/없음"
 :width 480
 :height 36
 (lambda (appearance)
   (find-bar-of (view-of '() #f appearance) search-without-a-match)))

(define-example
 "찾기 줄/너무 많음"
 :width 480
 :height 36
 (lambda (appearance)
   (find-bar-of
    (view-of '() #f appearance)
    search-with-too-many-matches)))

(define-example
 "고르는 칸/고른 것"
 :width 60
 :height 40
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (alone-in-its-frame
      ((choice-of-setting "알림" look)
       "켬"
       #t
       (list 'save-setting :notifications #t))
      look))))

(define-example
 "고르는 칸/고르지 않은 것"
 :width 60
 :height 40
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (alone-in-its-frame
      ((choice-of-setting "알림" look)
       "끔"
       #f
       (list 'save-setting :notifications #f))
      look))))

(define-example
 "설정의 줄/여럿 중 하나"
 :width 464
 :height (get sizes :size-row)
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (on-raised
      ((row-of-setting "알림" look)
       (second-line setting-of-notifications free-notifications)
       (controls-of setting-of-notifications free-notifications look))
      appearance))))

(define-example
 "설정의 줄/고르는 창"
 :width 464
 :height (get sizes :size-row)
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (on-raised
      ((row-of-setting "새 탭의 폴더" look)
       (second-line setting-of-folder free-folder)
       (controls-of setting-of-folder free-folder look))
      appearance))))

(define-example
 "설정의 줄/올리고 내림"
 :width 464
 :height (get sizes :size-row)
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (on-raised
      ((row-of-setting "글자 크기" look)
       (second-line setting-of-size free-size)
       (controls-of setting-of-size free-size look))
      appearance))))

(define-example
 "설정의 줄/파일이 정한 값"
 :width 464
 :height (get sizes :size-row)
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (on-raised
      ((row-of-setting "글자 크기" look)
       (second-line setting-of-size size-of-a-file)
       (controls-of setting-of-size size-of-a-file look))
      appearance))))

(define-example
 "설정의 줄/macOS가 막은 알림"
 :width 464
 :height (get sizes :size-row)
 (lambda (appearance)
   (let ((look (look-in appearance))
         (option (put free-notifications :refused #t)))
     (on-raised
      ((row-of-setting "알림" look)
       (second-line setting-of-notifications option)
       (controls-of setting-of-notifications option look))
      appearance))))

(define-example
 "설정의 줄/긴 값"
 :width 464
 :height (get sizes :size-row)
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (on-raised
      ((row-of-setting "새 탭의 폴더" look)
       (second-line setting-of-folder folder-with-a-long-name)
       (controls-of setting-of-folder folder-with-a-long-name look))
      appearance))))

(define-example
 "설정 화면/고를 수 있음"
 :width 960
 :height 800
 (lambda (appearance)
   (settings-of (view-of '() #f appearance) free-options)))

(define-example
 "설정 화면/파일이 정한 값"
 :width 960
 :height 800
 (lambda (appearance)
   (settings-of
    (view-of '() #f appearance)
    options-with-a-font-of-a-file)))

(define-example
 "설정 화면/기본 설정을 쓰는 중"
 :width 960
 :height 800
 (lambda (appearance)
   (settings-of (view-of '() #f appearance) options-of-the-default)))

(define-example
 "설정 화면/좁은 화면"
 :width 240
 :height 320
 (lambda (appearance)
   (settings-of (view-of '() #f appearance) free-options)))

(define-example
 "폴더의 줄/고른 폴더"
 :width (get sizes :size-start)
 :height (get sizes :size-folder)
 (lambda (appearance)
   ((row-among-folders #t (look-in appearance))
    "shop"
    "~/shop"
    (list 'choose-start-folder "~/shop"))))

(define-example
 "폴더의 줄/고르지 않은 폴더"
 :width (get sizes :size-start)
 :height (get sizes :size-folder)
 (lambda (appearance)
   ((row-among-folders #f (look-in appearance))
    "shop"
    "~/shop"
    (list 'choose-start-folder "~/shop"))))

(define-example
 "폴더의 줄/긴 경로"
 :width (get sizes :size-start)
 :height (get sizes :size-folder)
 (lambda (appearance)
   ((row-among-folders #t (look-in appearance))
    (name-of-folder folder-with-a-long-path)
    folder-with-a-long-path
    (list 'choose-start-folder folder-with-a-long-path))))

(define-example
 "폴더의 줄/다른 폴더 고르기"
 :width (get sizes :size-start)
 :height (get sizes :size-folder)
 (lambda (appearance)
   ((row-among-folders #f (look-in appearance))
    "다른 폴더 고르기…"
    ""
    (list 'choose-other-start-folder))))

(define-example
 "으뜸 단추/시작"
 :width (get sizes :size-start)
 :height (get sizes :size-main-button)
 (lambda (appearance)
   (on-panel
    (main-button "시작" 'start-in-chosen-folder (look-in appearance))
    appearance)))

(define-example
 "처음 화면/쓰던 폴더"
 :width 960
 :height 800
 (lambda (appearance)
   (first-start-of (view-of '() #f appearance) folders-with-home)))

(define-example
 "처음 화면/홈 폴더만"
 :width 960
 :height 800
 (lambda (appearance)
   (first-start-of (view-of '() #f appearance) (list home-folder))))

(define-example
 "처음 화면/낮은 창"
 :width 480
 :height 320
 (lambda (appearance)
   (first-start-of (view-of '() #f appearance) folders-with-home)))

(define-window-example
 "창/탭 여럿"
 (table :tabs several-tabs :selected (id-of-second several-tabs)))

(define-window-example "창/탭 없음" (table))

(define-window-example
 "창/서랍 열림"
 (table
  :tabs (list
         (table :name "로그인" :place "fix-login" :drawer #t)
         (table :name "결제"))))

(define-window-example
 "창/좁은 창"
 (table
  :tabs several-tabs
  :selected (id-of-second several-tabs)
  :window (table :width 480 :height 320)))
