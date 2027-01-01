(define marks
  (table
   :blocked "◆"
   :error "✕"
   :done "✓"
   :idle "○"
   :ended "■"
   :off "□"))

(define colors-of-states
  (table
   :blocked :color-text-waiting
   :error :color-text-error
   :done :color-text-done))

(define accessible-names-of-states
  (table
   :error "오류"
   :done "완료"
   :idle "쉬는 중"
   :working "작업 중"
   :ended "끝남"
   :off "꺼짐"
   :unreported ""))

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

(define (accessible-name-of-waiting kind)
  (case kind
    ((:permission) "허락 필요")
    ((:question) "답변 필요")
    ((:auth) "로그인 필요")
    (else "확인 필요")))

(define (accessible-name-of-state state tab)
  (if (eq? state :blocked)
      (accessible-name-of-waiting (get tab :kind))
      (get accessible-names-of-states state)))

(define (is-not-empty text)
  (not (string=? text "")))

(define (accessible-name-of-row tab name-of-state)
  (string-join
   (cons (get tab :name)
         (filter is-not-empty (list (get tab :place) name-of-state)))
   ", "))

(define (color-of-state state look)
  (get look (get colors-of-states state :color-text-quiet)))

(define (centred-on background child)
  (column
   :align :center
   :background background
   (row :grow 1 :align :center child)))

(define (centred-on-panel child look)
  (centred-on (get look :color-background-panel) child))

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
         (state (state-of tab))
         (name-of-state (accessible-name-of-state state tab)))
    (row
     :height (get sizes :size-row)
     :padding (get sizes :spacing-row)
     :gap (get sizes :spacing-in-row)
     :radius (get sizes :radius-control)
     :align :center
     :background (background-of shown look)
     :hover-background (hover-background-of shown look)
     :pressed-background (get look :color-background-shown)
     :label (accessible-name-of-row tab name-of-state)
     :on-click (list 'select-tab id)
     :on-double-click (list 'rename-tab id)
     :on-secondary-click (list 'open-tab-menu id)
     :moves-tab id
     (mark-of state name-of-state look)
     (column
      :grow 1
      :gap (get sizes :spacing-lines)
      (text
       :size (get sizes :text-name)
       :weight (name-weight shown)
       :color (get look :color-text-primary)
       :name-of id
       (get tab :name))
      (text
       :size (get sizes :text-small)
       :color (get look :color-text-quiet)
       (get tab :place))))))

(define (button-read-as label)
  (lambda (words command look)
    (row
     :width (get sizes :size-button)
     :height (get sizes :size-control)
     :padding (get sizes :spacing-control)
     :radius (get sizes :radius-control)
     :align :center
     :border (get look :color-border-edge)
     :hover-background (get look :color-background-hover)
     :pressed-background (get look :color-background-shown)
     :label label
     :on-click (list command)
     (text
      :grow 1
      :size (get sizes :text-small)
      :color (get look :color-text-primary)
      :text-align :center
      words))))

(define (button-of words command look)
  ((button-read-as words) words command look))

(define (button-of-setting name)
  (lambda (words command look)
    ((button-read-as (string-append name " " words)) words command look)))

(define (accessible-name-of-choice name words is-chosen)
  (string-join
   (append (list name words) (if is-chosen (list "고름") '()))
   ", "))

(define (fill-of-choice is-chosen look)
  (if is-chosen
      (list :background (get look :color-background-shown))
      '()))

(define (choice-of-setting name look)
  (lambda (words is-chosen command)
    (apply
     row
     :width (get sizes :size-choice)
     :padding (get sizes :spacing-control)
     :radius (get sizes :radius-choice)
     :align :center
     :hover-background (hover-background-of is-chosen look)
     :pressed-background (get look :color-background-shown)
     :label (accessible-name-of-choice name words is-chosen)
     :on-click command
     (append
      (fill-of-choice is-chosen look)
      (list
       (text
        :grow 1
        :size (get sizes :text-small)
        :weight (name-weight is-chosen)
        :color (get look :color-text-primary)
        :text-align :center
        words))))))

(define (frame-of-choices choices look)
  (row
   :height (get sizes :size-control)
   :padding (get sizes :spacing-track)
   :radius (get sizes :radius-control)
   :align :stretch
   :border (get look :color-border-edge)
   choices))

(define (line-under-the-name words look)
  (if (is-not-empty words)
      (list
       (text
        :size (get sizes :text-small)
        :color (get look :color-text-quiet)
        words))
      '()))

(define (row-of-setting name look)
  (lambda (words controls)
    (row
     :height (get sizes :size-row)
     :padding (get sizes :spacing-row)
     :gap (get sizes :spacing-in-row)
     :align :center
     (column
      :grow 1
      :gap (get sizes :spacing-lines)
      (text
       :size (get sizes :text-name)
       :color (get look :color-text-primary)
       name)
      (line-under-the-name words look))
     (row
      :gap (get sizes :spacing-control)
      controls))))
