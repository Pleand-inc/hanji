(define marks
  (table :blocked "◆" :error "✕" :done "✓" :idle "○"))

(define texts-of-states
  (table :error "오류" :done "완료" :off "꺼짐" :ended "끝남"))

(define accessible-names-of-marks-alone
  (table :working "작업 중" :idle "쉬는 중"))

(define (state-while-running tab)
  (if (and (eq? (get tab :status) :done) (get tab :seen))
      :idle
      (or (get tab :status) :unreported)))

(define (state-after-end tab)
  (if (and (memq (get tab :status) '(:done :error))
           (not (get tab :seen)))
      (get tab :status)
      :ended))

(define (state-of tab)
  (case (get tab :condition)
    ((:off) :off)
    ((:ended) (state-after-end tab))
    (else (state-while-running tab))))

(define (text-of-blocked kind)
  (case kind
    ((:permission) "허락 필요")
    ((:question) "답변 필요")
    ((:auth) "로그인 필요")
    (else "확인 필요")))

(define (text-of-state state tab)
  (if (eq? state :blocked)
      (text-of-blocked (get tab :kind))
      (get texts-of-states state #f)))

(define (accessible-name-of-state state text-shown)
  (or text-shown
      (get accessible-names-of-marks-alone state #f)))

(define (accessible-name-of-row name name-of-state)
  (if name-of-state
      (string-append name ", " name-of-state)
      name))

(define (color-of-state state look)
  (get look state (get look :quiet)))

(define (mark-of state name color)
  (if (eq? state :working)
      (turning-sign :width 14 :size 12 :color color :label name)
      (text :width 14 :size 12 :color color :label name
            (get marks state ""))))

(define (row-of tab shown look)
  (let* ((id (get tab :id))
         (name (get tab :name))
         (state (state-of tab))
         (text-shown (text-of-state state tab))
         (name-of-state (accessible-name-of-state state text-shown))
         (color (color-of-state state look)))
    (row
     :height 30
     :padding 6
     :gap 8
     :radius 6
     :align :center
     :background (background-of shown look)
     :hover-background (hover-background-of shown look)
     :label (accessible-name-of-row name name-of-state)
     :on-click (list 'select-tab id)
     :on-double-click (list 'rename-tab id)
     (mark-of state (or name-of-state "") color)
     (text
      :grow 1
      :size 13
      :weight (name-weight shown)
      :color (get look :text)
      :name-of id
      name)
     (text
      :width 64
      :size 12
      :color color
      (or text-shown "")))))

(define (agent-list-of view)
  (let ((look (look-of view)))
    (scroll
     :padding 8
     :gap 2
     (map (lambda (tab) (row-of tab (is-shown tab view) look))
          (get view :tabs)))))

(define-part :agent-list agent-list-of)
