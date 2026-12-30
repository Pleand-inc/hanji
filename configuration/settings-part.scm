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

(define (framed-choices-of setting option look)
  (let ((choices (choices-of setting option look)))
    (if (null? choices)
        '()
        (list (frame-of-choices choices look)))))

(define (controls-of setting option look)
  (if (get option :set-in)
      '()
      (append (framed-choices-of setting option look)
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

(define (rows-of settings options look)
  (map (lambda (setting)
         (row-of-option setting (option-of setting options) look))
       settings))

(define (with-lines-between rows look)
  (let ((row-above (car rows)) (rows-below (cdr rows)))
    (if (null? rows-below)
        (list (column row-above))
        (cons
         (column :border-bottom (get look :color-border-edge) row-above)
         (with-lines-between rows-below look)))))

(define (group-of-settings rows look)
  (column
   :padding (get sizes :spacing-row)
   :radius (get sizes :radius-group)
   :background (get look :color-background-raised)
   :border (get look :color-border-edge)
   (with-lines-between rows look)))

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
      :gap (get sizes :spacing-groups)
      (map (lambda (settings)
             (group-of-settings (rows-of settings options look) look))
           settings-in-groups)
      (group-of-settings
       (list ((row-of-the-file view) look) (row-of-the-agent look))
       look)))))

(define-part :settings settings-of)
