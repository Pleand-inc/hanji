(define marks
  (table :blocked "◆" :error "✕" :done "✓" :idle "○"))

(define colors-of-states
  (table
   :blocked :color-text-waiting
   :error :color-text-error
   :done :color-text-done))

(define texts-of-states
  (table :error "오류" :done "완료" :off "꺼짐" :ended "끝남"))

(define accessible-names-of-marks-alone
  (table :working "작업 중" :idle "쉬는 중"))

(define (look-in appearance)
  (if (eq? appearance :dark)
      dark-colors
      light-colors))

(define (background-of is-shown look)
  (get look
       (if is-shown :color-background-shown :color-background-panel)))

(define (hover-background-of is-shown look)
  (get look
       (if is-shown :color-background-shown :color-background-hover)))

(define (name-weight is-shown)
  (if is-shown :bold :regular))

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
  (get look (get colors-of-states state :color-text-quiet)))

(define (centred-on-panel child look)
  (column
   :align :center
   :background (get look :color-background-panel)
   (row :grow 1 :align :center child)))

(define (mark-of state name look)
  (let ((color (color-of-state state look)))
    (if (eq? state :working)
        (turning-sign
         :width (get sizes :size-mark)
         :size (get sizes :text-small)
         :color color
         :label name)
        (text
         :width (get sizes :size-mark)
         :size (get sizes :text-small)
         :color color
         :label name
         (get marks state "")))))

(define (row-of tab shown look)
  (let* ((id (get tab :id))
         (name (get tab :name))
         (state (state-of tab))
         (text-shown (text-of-state state tab))
         (name-of-state (accessible-name-of-state state text-shown)))
    (row
     :height (get sizes :size-row)
     :padding (get sizes :spacing-row)
     :gap (get sizes :spacing-in-row)
     :radius (get sizes :radius-control)
     :align :center
     :background (background-of shown look)
     :hover-background (hover-background-of shown look)
     :label (accessible-name-of-row name name-of-state)
     :on-click (list 'select-tab id)
     :on-double-click (list 'rename-tab id)
     (mark-of state (or name-of-state "") look)
     (text
      :grow 1
      :size (get sizes :text-name)
      :weight (name-weight shown)
      :color (get look :color-text-primary)
      :name-of id
      name)
     (text
      :width (get sizes :size-state)
      :size (get sizes :text-small)
      :color (color-of-state state look)
      (or text-shown "")))))

(define (button-of words command look)
  (row
   :width (get sizes :size-button)
   :height (get sizes :size-control)
   :padding (get sizes :spacing-control)
   :radius (get sizes :radius-control)
   :align :center
   :hover-background (get look :color-background-hover)
   :on-click (list command)
   (text
    :size (get sizes :text-small)
    :color (get look :color-text-primary)
    words)))
