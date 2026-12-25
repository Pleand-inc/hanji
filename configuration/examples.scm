(define plain-tab
  (table
   :id (car places-of-most-tabs)
   :name "로그인"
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

(define tab-with-long-name
  (put (tab-blocked-by :permission)
       :name
       "지난달의 결제 내역을 다시 맞추고 환불 요청을 하나씩 확인한 뒤 정산 보고서를 만들어 재무팀에게 보내고 답을 기다리는 일을 맡아서 하는 에이전트"))

(define (tab-at-place tab place)
  (put tab :id place))

(define (tabs-in-their-places tabs)
  (map tab-at-place tabs places-of-most-tabs))

(define several-tabs
  (tabs-in-their-places
   (list
    (tab-with-status :working)
    (put (tab-blocked-by :permission) :name "결제")
    (put (tab-with-status :done) :name "정산")
    (put (tab-with-status :idle) :name "배포")
    (put (tab-with-condition :ended) :name "문서"))))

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
  (table :tabs tabs :selected selected :appearance appearance))

(define (on-panel child appearance)
  (column
   :background (get (look-in appearance) :color-background-panel)
   child))

(define-example
 "목록의 줄/상태 없음"
 :width 224
 :height 30
 (lambda (appearance)
   (row-of plain-tab #f (look-in appearance))))

(define-example
 "목록의 줄/작업 중"
 :width 224
 :height 30
 (lambda (appearance)
   (row-of (tab-with-status :working) #f (look-in appearance))))

(define-example
 "목록의 줄/쉬는 중"
 :width 224
 :height 30
 (lambda (appearance)
   (row-of (tab-with-status :idle) #f (look-in appearance))))

(define-example
 "목록의 줄/허락 필요"
 :width 224
 :height 30
 (lambda (appearance)
   (row-of (tab-blocked-by :permission) #f (look-in appearance))))

(define-example
 "목록의 줄/답변 필요"
 :width 224
 :height 30
 (lambda (appearance)
   (row-of (tab-blocked-by :question) #f (look-in appearance))))

(define-example
 "목록의 줄/로그인 필요"
 :width 224
 :height 30
 (lambda (appearance)
   (row-of (tab-blocked-by :auth) #f (look-in appearance))))

(define-example
 "목록의 줄/확인 필요"
 :width 224
 :height 30
 (lambda (appearance)
   (row-of (tab-with-status :blocked) #f (look-in appearance))))

(define-example
 "목록의 줄/오류"
 :width 224
 :height 30
 (lambda (appearance)
   (row-of (tab-with-status :error) #f (look-in appearance))))

(define-example
 "목록의 줄/완료"
 :width 224
 :height 30
 (lambda (appearance)
   (row-of (tab-with-status :done) #f (look-in appearance))))

(define-example
 "목록의 줄/꺼짐"
 :width 224
 :height 30
 (lambda (appearance)
   (row-of (tab-with-condition :off) #f (look-in appearance))))

(define-example
 "목록의 줄/끝남"
 :width 224
 :height 30
 (lambda (appearance)
   (row-of (tab-with-condition :ended) #f (look-in appearance))))

(define-example
 "목록의 줄/보이는 탭"
 :width 224
 :height 30
 (lambda (appearance)
   (row-of plain-tab #t (look-in appearance))))

(define-example
 "목록의 줄/긴 이름"
 :width 224
 :height 30
 (lambda (appearance)
   (row-of tab-with-long-name #f (look-in appearance))))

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
 "단추/새 탭"
 :width 60
 :height 40
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (centred-on-panel (button-of "새 탭" 'new-tab look) look))))

(define-example
 "에이전트 목록/탭 여럿"
 :width 240
 :height 480
 (lambda (appearance)
   (on-panel
    (agent-list-of
     (view-of several-tabs (id-of-second several-tabs) appearance))
    appearance)))

(define-example
 "에이전트 목록/탭 없음"
 :width 240
 :height 480
 (lambda (appearance)
   (on-panel (agent-list-of (view-of '() #f appearance)) appearance)))

(define-example
 "에이전트 목록/넘치는 목록"
 :width 240
 :height 320
 (lambda (appearance)
   (on-panel
    (agent-list-of
     (view-of most-tabs (get (car most-tabs) :id) appearance))
    appearance)))

(define-example
 "탭 줄/탭 셋"
 :width 480
 :height 32
 (lambda (appearance)
   (on-panel
    (tab-bar-of
     (view-of three-tabs (id-of-second three-tabs) appearance))
    appearance)))

(define-window-example
 "창/탭 여럿"
 (table :tabs several-tabs :selected (id-of-second several-tabs)))

(define-window-example "창/탭 없음" (table))

(define-window-example
 "창/서랍 열림"
 (table
  :tabs (list (table :name "로그인" :drawer #t) (table :name "결제"))))

(define-window-example
 "창/좁은 창"
 (table
  :tabs several-tabs
  :selected (id-of-second several-tabs)
  :window (table :width 480 :height 320)))
