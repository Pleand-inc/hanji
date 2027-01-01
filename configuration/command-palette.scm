(define name-of-command-field "명령 이름")

(define (text-of-command-field typed look)
  (let ((is-typed (is-not-empty typed)))
    (text
     :grow 1
     :size (get sizes :text-body)
     :color (get look (if is-typed :color-text-primary :color-text-quiet))
     :label name-of-command-field
     :find-field #t
     (if is-typed typed name-of-command-field))))

(define (words-without-command look)
  (row
   :height (get sizes :size-command)
   :padding (get sizes :spacing-list)
   :align :center
   (text
    :grow 1
    :size (get sizes :text-name)
    :color (get look :color-text-quiet)
    "맞는 명령이 없어요")))

(define (rows-of-commands commands look)
  (if (null? commands)
      (list (words-without-command look))
      (map (lambda (command) (row-of-command command look)) commands)))

(define (command-palette-of view palette)
  (let ((look (look-in (get view :appearance))))
    (column
     :width (get sizes :size-command-palette)
     :background (get look :color-background-raised)
     :border (get look :color-border-edge)
     :radius (get sizes :radius-group)
     (row
      :height (get sizes :size-command-field)
      :padding (get sizes :spacing-setting)
      :align :center
      :border-bottom (get look :color-border-edge)
      (text-of-command-field (get palette :text) look))
     (scroll
      :grow 1
      :padding (get sizes :spacing-control)
      (rows-of-commands (get palette :commands) look)))))

(define-part :command-palette command-palette-of)
