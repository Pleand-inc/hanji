(define text-title (get sizes :text-title))
(define text-sign (get sizes :text-sign))
(define text-body (get sizes :text-body))
(define text-name (get sizes :text-name))
(define text-small (get sizes :text-small))
(define size-list (get sizes :size-list))
(define size-start (get sizes :size-start))
(define size-page (get sizes :size-page))
(define size-row (get sizes :size-row))
(define size-folder (get sizes :size-folder))
(define size-setting (get sizes :size-setting))
(define size-sample (get sizes :size-sample))
(define size-line (get sizes :size-line))
(define size-main-button (get sizes :size-main-button))
(define size-mark (get sizes :size-mark))
(define size-control (get sizes :size-control))
(define size-button (get sizes :size-button))
(define size-choice (get sizes :size-choice))
(define size-wide-choice (get sizes :size-wide-choice))
(define size-number (get sizes :size-number))
(define size-switch (get sizes :size-switch))
(define size-knob (get sizes :size-knob))
(define size-command-palette (get sizes :size-command-palette))
(define size-command-field (get sizes :size-command-field))
(define size-command (get sizes :size-command))
(define size-drawer (get sizes :size-drawer))
(define spacing-page (get sizes :spacing-page))
(define spacing-folder (get sizes :spacing-folder))
(define spacing-list (get sizes :spacing-list))
(define spacing-rows (get sizes :spacing-rows))
(define spacing-groups (get sizes :spacing-groups))
(define spacing-title (get sizes :spacing-title))
(define spacing-setting (get sizes :spacing-setting))
(define spacing-sample (get sizes :spacing-sample))
(define spacing-row (get sizes :spacing-row))
(define spacing-in-row (get sizes :spacing-in-row))
(define spacing-lines (get sizes :spacing-lines))
(define spacing-control (get sizes :spacing-control))
(define spacing-track (get sizes :spacing-track))
(define spacing-bar (get sizes :spacing-bar))
(define radius-control (get sizes :radius-control))
(define radius-choice (get sizes :radius-choice))
(define radius-switch (get sizes :radius-switch))
(define radius-knob (get sizes :radius-knob))
(define radius-group (get sizes :radius-group))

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

(define states-that-ask '(:blocked :error :done))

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
         :width size-mark
         :size text-small
         :color color
         :label name)
        (text
         :width size-mark
         :size text-small
         :color color
         :label name
         (get marks state "")))))

(define (row-of tab shown look)
  (let* ((id (get tab :id))
         (state (state-of tab))
         (name-of-state (accessible-name-of-state state tab))
         (place-and-state
          (filter is-not-empty (list (get tab :place) name-of-state))))
    (row
     :height size-row
     :padding spacing-row
     :gap spacing-in-row
     :radius radius-control
     :align :center
     :background (background-of shown look)
     :hover-background (hover-background-of shown look)
     :pressed-background (get look :color-background-shown)
     :label (string-join (cons (get tab :name) place-and-state) ", ")
     :on-click (list 'select-tab id)
     :on-double-click (list 'rename-tab id)
     :on-secondary-click (list 'open-tab-menu id)
     :moves-tab id
     (mark-of state name-of-state look)
     (column
      :grow 1
      :gap spacing-lines
      (text
       :size text-name
       :weight (name-weight shown)
       :color (get look :color-text-primary)
       :name-of id
       (get tab :name))
      (text
       :size text-small
       :color (color-of-state state look)
       (if (memq state states-that-ask)
           (string-join (reverse place-and-state) " · ")
           (get tab :place)))))))

(define (key-at-the-edge command look)
  (text
   :grow 1
   :size text-small
   :color (get look :color-text-quiet)
   :text-align :end
   (key-of command)))

(define (key-at-the-end command look)
  (if (is-not-empty (key-of command))
      (list (key-at-the-edge command look))
      '()))

(define (line-of-list sign words command)
  (lambda (is-marked look)
    (row
     :height size-line
     :padding spacing-row
     :gap spacing-in-row
     :radius radius-control
     :align :center
     :background (background-of is-marked look)
     :hover-background (hover-background-of is-marked look)
     :pressed-background (get look :color-background-shown)
     :label words
     :on-click (list command)
     (text
      :width size-mark
      :size text-sign
      :color (get look :color-text-quiet)
      sign)
     (text
      :grow 1
      :size text-name
      :weight (name-weight is-marked)
      :color (get look :color-text-primary)
      words)
     (key-at-the-end command look))))

(define (small-button sign label command)
  (lambda (look)
    (row
     :width size-control
     :height size-line
     :radius radius-control
     :align :center
     :hover-background (get look :color-background-hover)
     :pressed-background (get look :color-background-shown)
     :label label
     :on-click (list command)
     (text
      :grow 1
      :size text-sign
      :color (get look :color-text-quiet)
      :text-align :center
      sign))))

(define (button-of words command look)
  (row
   :width size-button
   :height size-control
   :padding spacing-control
   :radius radius-control
   :align :center
   :border (get look :color-border-edge)
   :hover-background (get look :color-background-hover)
   :pressed-background (get look :color-background-shown)
   :label words
   :on-click (list command)
   (text
    :grow 1
    :size text-small
    :color (get look :color-text-primary)
    :text-align :center
    words)))

(define (accessible-name-of-chosen words is-chosen)
  (string-join (append words (if is-chosen (list "고름") '())) ", "))

(define (fill-of-choice is-chosen look)
  (let ((thumb (get look :color-background-thumb)))
    (if is-chosen
        (list :background thumb :hover-background thumb)
        (list :hover-background (get look :color-background-shown)))))

(define (choice-of-setting name width look)
  (lambda (words is-chosen command)
    (apply
     row
     :width width
     :padding spacing-control
     :radius radius-choice
     :align :center
     :pressed-background (get look :color-background-thumb)
     :label (accessible-name-of-chosen (list name words) is-chosen)
     :on-click command
     (append
      (fill-of-choice is-chosen look)
      (list
       (text
        :grow 1
        :size text-small
        :weight (name-weight is-chosen)
        :color (get look :color-text-primary)
        :text-align :center
        words))))))

(define (sample-of-terminal look)
  (terminal-sample
   :height size-sample
   :padding spacing-sample
   :radius radius-group
   :background (get look :color-background-accent)
   :border (get look :color-border-edge)))

(define (on-the-track children look)
  (row
   :height size-control
   :padding spacing-track
   :radius radius-control
   :align :stretch
   :background (get look :color-background-track)
   children))

(define (knob-of-switch look)
  (row
   :width size-knob
   :height size-knob
   :radius radius-knob
   :background (get look :color-background-knob)))

(define (face-of-switch is-on look)
  (let ((on (get look :color-background-accent))
        (off (get look :color-background-off)))
    (if is-on
        (list :background on
              :hover-background (get look :color-background-accent-hover)
              :pressed-background off)
        (list :background off
              :hover-background (get look :color-background-off-hover)
              :pressed-background on))))

(define (switch-of-setting name is-on look)
  (lambda (command)
    (let ((knob (knob-of-switch look)) (rest (row :grow 1)))
      (apply
       row
       :width size-switch
       :padding spacing-track
       :radius radius-switch
       :label (string-append name ", " (if is-on "켬" "끔"))
       :on-click command
       (append
        (face-of-switch is-on look)
        (if is-on (list rest knob) (list knob rest)))))))

(define (step-of-size name look)
  (lambda (sign words command)
    (row
     :width size-control
     :radius radius-choice
     :align :center
     :hover-background (get look :color-background-shown)
     :pressed-background (get look :color-background-thumb)
     :label (string-append name " " words)
     :on-click (list command)
     (text
      :grow 1
      :size text-body
      :color (get look :color-text-primary)
      :text-align :center
      sign))))

(define (steps-of-size name size look)
  (let ((step (step-of-size name look)))
    (on-the-track
     (list
      (step "−" "작게" 'make-font-smaller)
      (row
       :width size-number
       :align :center
       (text
        :grow 1
        :size text-small
        :weight :bold
        :color (get look :color-text-primary)
        :text-align :center
        size))
      (step "+" "크게" 'make-font-larger))
     look)))

(define (line-under-the-name words look)
  (if (is-not-empty words)
      (list
       (text
        :size text-small
        :color (get look :color-text-quiet)
        words))
      '()))

(define (between-two-edges nodes)
  (append (list (row)) nodes (list (row))))

(define (row-of-the-settings face children)
  (apply
   row
   :height size-setting
   :gap spacing-setting
   :align :center
   (append face (between-two-edges children))))

(define (lines-of-setting name words look)
  (column
   :grow 1
   :gap spacing-lines
   (text
    :size text-body
    :color (get look :color-text-primary)
    name)
   (line-under-the-name words look)))

(define (row-of-setting name words look)
  (lambda (controls)
    (row-of-the-settings
     '()
     (cons (lines-of-setting name words look) controls))))

(define (value-with-an-arrow value look)
  (row
   :grow 1
   :gap spacing-in-row
   :align :center
   (text
    :grow 1
    :size text-name
    :color (get look :color-text-quiet)
    :text-align :end
    value)
   (text
    :width size-mark
    :size text-body
    :color (get look :color-text-quiet)
    :text-align :end
    "›")))

(define (row-that-opens name words look)
  (lambda (value command)
    (row-of-the-settings
     (list
      :radius radius-group
      :hover-background (get look :color-background-hover)
      :pressed-background (get look :color-background-shown)
      :label (string-append name ", " value)
      :on-click (list command))
     (list
      (lines-of-setting name words look)
      (value-with-an-arrow value look)))))

(define (face-of-chosen-folder look)
  (let ((ground (get look :color-background-raised)))
    (list
     :background ground
     :hover-background ground
     :border (get look :color-border-accent))))

(define (face-of-another-folder look)
  (list
   :background (get look :color-background-page)
   :hover-background (get look :color-background-hover)))

(define (frame-of-folder is-chosen look)
  (append
   (list
    :height size-folder
    :gap spacing-folder
    :radius radius-group
    :align :center
    :pressed-background (get look :color-background-shown))
   (if is-chosen
       (face-of-chosen-folder look)
       (face-of-another-folder look))))

(define (name-of-row words is-chosen look)
  (text
   :size text-body
   :weight (name-weight is-chosen)
   :color (get look :color-text-primary)
   words))

(define (sign-of-the-chosen is-chosen look)
  (text
   :width size-mark
   :size text-small
   :color (get look :color-text-primary)
   (if is-chosen (get marks :done) "")))

(define (row-among-folders is-chosen look)
  (lambda (words path command)
    (apply
     row
     :label (accessible-name-of-chosen
             (filter is-not-empty (list words path))
             is-chosen)
     :on-click command
     (append
      (frame-of-folder is-chosen look)
      (between-two-edges
       (list
        (column
         :grow 1
         :gap spacing-lines
         (name-of-row words is-chosen look)
         (line-under-the-name path look))
        (sign-of-the-chosen is-chosen look)))))))

(define (row-of-folder folder is-chosen look)
  ((row-among-folders is-chosen look)
   (name-of-folder folder)
   folder
   (list 'choose-start-folder folder)))

(define (row-of-other-folders look)
  ((row-among-folders #f look)
   "다른 폴더 고르기…"
   ""
   (list 'choose-other-start-folder)))

(define (row-of-command command look)
  (let ((title (get command :title))
        (name (get command :name))
        (is-chosen (get command :chosen))
        (shown (get look :color-background-shown)))
    (apply
     row
     :height size-command
     :padding spacing-list
     :gap spacing-in-row
     :radius radius-control
     :align :center
     :hover-background (hover-background-of is-chosen look)
     :pressed-background shown
     :label (accessible-name-of-chosen (list title) is-chosen)
     :on-click (list name)
     (append
      (if is-chosen (list :background shown) '())
      (list
       (text
        :grow 2
        :size text-name
        :weight (name-weight is-chosen)
        :color (get look :color-text-primary)
        title)
       (key-at-the-edge name look))))))

(define (main-button words command look)
  (row
   :height size-main-button
   :radius radius-group
   :align :center
   :background (get look :color-background-accent)
   :hover-background (get look :color-background-accent-hover)
   :pressed-background (get look :color-background-accent-pressed)
   :label words
   :on-click (list command)
   (text
    :grow 1
    :size text-body
    :weight :bold
    :color (get look :color-text-on-accent)
    :text-align :center
    words)))
