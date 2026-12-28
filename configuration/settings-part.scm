(define (choices-of setting option look)
  (let ((choice (choice-of-setting (get setting :name) look)))
    (map (lambda (offered)
           (choice (get offered :words)
                   (is-in-force offered option)
                   (list 'save-setting
                         (get setting :option)
                         (get offered :value))))
         (get setting :values))))

(define (buttons-of setting look)
  (let ((button (button-of-setting (get setting :name))))
    (map (lambda (offered)
           (button (get offered :words) (get offered :command) look))
         (get setting :buttons))))

(define (controls-of setting option look)
  (if (get option :set-in)
      '()
      (append (choices-of setting option look)
              (buttons-of setting look))))

(define (row-of-option setting option look)
  ((row-of-setting (get setting :name) look)
   (second-line setting option)
   (controls-of setting option look)))

(define (row-that-opens name words command)
  (lambda (look)
    ((row-of-setting name look)
     words
     (list ((button-of-setting name) "열기" command look)))))

(define (row-of-the-file view)
  (row-that-opens "설정 파일" (get view :first-file) 'open-settings-file))

(define row-of-the-agent
  (row-that-opens "에이전트에게 맡기기" "" 'open-settings-agent))

(define (head-of-settings look)
  (row
   :padding (get sizes :spacing-list)
   :align :center
   (text
    :grow 1
    :size (get sizes :text-name)
    :weight :bold
    :color (get look :color-text-primary)
    "설정")
   (button-of "닫기" 'close-settings look)))

(define (settings-of view options)
  (let ((look (look-in (get view :appearance))))
    (column
     :grow 1
     :background (get look :color-background-panel)
     (head-of-settings look)
     (scroll
      :grow 1
      :padding (get sizes :spacing-list)
      :gap (get sizes :spacing-rows)
      (map (lambda (setting)
             (row-of-option setting (option-of setting options) look))
           settings-in-order)
      ((row-of-the-file view) look)
      (row-of-the-agent look)))))

(define-part :settings settings-of)
