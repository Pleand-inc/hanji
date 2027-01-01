(define (switch-for setting option look)
  (let ((is-on (get option :value)))
    ((switch-of-setting (get setting :name) is-on look)
     (list 'save-setting (get setting :option) (not is-on)))))

(define (choices-for setting option look)
  (let ((choice
         (choice-of-setting
          (get setting :name)
          (get sizes (get setting :width))
          look)))
    (on-the-track
     (map (lambda (offered)
            (choice (get offered :words)
                    (is-in-force offered option)
                    (list 'save-setting
                          (get setting :option)
                          (get offered :value))))
          (get setting :values))
     look)))

(define (control-for setting option look)
  (case (get setting :control)
    ((:switch) (switch-for setting option look))
    ((:choices) (choices-for setting option look))
    (else
     (steps-of-size
      (get setting :name)
      (words-in-force setting option)
      look))))

(define (row-that-opens-for setting option look)
  ((row-that-opens
    (get setting :name)
    (second-line setting option)
    look)
   (words-in-force setting option)
   (get setting :command)))

(define (row-with-a-control-for setting option look)
  ((row-of-setting
    (get setting :name)
    (second-line setting option)
    look)
   (if (get option :set-in)
       '()
       (list (control-for setting option look)))))

(define (row-of-option setting option look)
  (if (and (eq? (get setting :control) :opener)
           (not (get option :set-in)))
      (row-that-opens-for setting option look)
      (row-with-a-control-for setting option look)))

(define (rows-of settings options look)
  (map (lambda (setting)
         (row-of-option setting (option-of setting options) look))
       settings))

(define (row-of-the-agent look)
  ((row-that-opens "Claude에게 맡기기" "화면, 명령, 단축키를 말로 바꿔요" look)
   "새 탭에서 열기"
   'open-settings-agent))

(define (row-of-the-file view look)
  ((row-that-opens "설정 파일" "Lisp로 직접 바꿔요. 저장하면 바로 적용돼요" look)
   (name-of-folder (get view :first-file))
   'open-settings-file))

(define (with-lines-between rows look)
  (let ((row-above (car rows)) (rows-below (cdr rows)))
    (if (null? rows-below)
        (list (column row-above))
        (cons
         (column :border-bottom (get look :color-border-edge) row-above)
         (with-lines-between rows-below look)))))

(define (surface-of-rows rows look)
  (column
   :radius (get sizes :radius-group)
   :background (get look :color-background-raised)
   :border (get look :color-border-edge)
   (with-lines-between rows look)))

(define (under-a-title title children look)
  (column
   :gap (get sizes :spacing-title)
   (text
    :size (get sizes :text-name)
    :weight :bold
    :color (get look :color-text-primary)
    title)
   children))

(define (group-of-settings group options look)
  (let ((rows
         (surface-of-rows (rows-of (get group :settings) options look) look)))
    (under-a-title
     (get group :title)
     (if (get group :has-sample)
         (list (sample-of-terminal look) rows)
         (list rows))
     look)))

(define (head-of-settings look)
  (row
   :align :center
   (text
    :grow 1
    :size (get sizes :text-title)
    :weight :bold
    :color (get look :color-text-primary)
    "설정")
   ((small-button "✕" "닫기" 'close-settings) look)))

(define (settings-of view options)
  (let ((look (look-in (get view :appearance))))
    (column
     :grow 1
     :background (get look :color-background-page)
     :focus-border (get look :color-border-accent)
     (scroll
      :grow 1
      :padding (get sizes :spacing-page)
      :align :center
      (column
       :width (at-most (get sizes :size-page))
       :gap (get sizes :spacing-groups)
       (head-of-settings look)
       (map (lambda (group) (group-of-settings group options look))
            settings-in-groups)
       (under-a-title
        "직접 만들기"
        (list
         (surface-of-rows
          (list (row-of-the-agent look) (row-of-the-file view look))
          look))
        look))))))

(define-part :settings settings-of)
