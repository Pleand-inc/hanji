(define name-of-command-field "명령 이름이나 (식)")

(define (text-of-command-field palette look)
  (let* ((typed (get palette :text)) (is-typed (is-not-empty typed)))
    (text
     :grow 1
     :size text-body
     :font (if (get palette :expression) :terminal :interface)
     :color (get look (if is-typed :color-text-primary :color-text-quiet))
     :label name-of-command-field
     :find-field #t
     (if is-typed typed name-of-command-field))))

(define (words-without-command look)
  (row
   :height size-command
   :padding spacing-list
   :align :center
   (text
    :grow 1
    :size text-name
    :color (get look :color-text-quiet)
    "맞는 명령이 없어요")))

(define (rows-of-commands commands look)
  (if (null? commands)
      (list (words-without-command look))
      (map (lambda (command) (row-of-command command look)) commands)))

(define (row-of-command-field palette look)
  (row
   :height size-command-field
   :padding spacing-setting
   :align :center
   (text-of-command-field palette look)))

(define (sentence-of-answer sentence look)
  (text
   :size text-name
   :color (get look :color-text-error)
   sentence))

(define (lines-of-answer lines color)
  (column
   (map (lambda (line)
          (text
           :size text-small
           :font :terminal
           :color color
           line))
        lines)))

(define (words-of-answer answer look)
  (let ((sentence (get answer :sentence)) (lines (get answer :lines)))
    (if sentence
        (list
         (sentence-of-answer sentence look)
         (if (null? lines)
             #f
             (lines-of-answer lines (get look :color-text-quiet))))
        (lines-of-answer lines (get look :color-text-primary)))))

(define (answer-in-palette answer look)
  (scroll
   :grow 1
   :padding spacing-setting
   :gap spacing-control
   (words-of-answer answer look)))

(define (list-in-palette commands look)
  (scroll
   :grow 1
   :padding spacing-control
   (rows-of-commands commands look)))

(define (under-command-field palette look)
  (let ((answer (get palette :answer)))
    (cond
     (answer (answer-in-palette answer look))
     ((get palette :expression) #f)
     (else (list-in-palette (get palette :commands) look)))))

(define (command-palette-of view palette)
  (let* ((look (look-in (get view :appearance)))
         (field (row-of-command-field palette look))
         (under (under-command-field palette look)))
    (column
     :width size-command-palette
     :background (get look :color-background-raised)
     :border (get look :color-border-edge)
     :radius radius-group
     (if under
         (column :border-bottom (get look :color-border-edge) field)
         field)
     under)))

(define-part :command-palette command-palette-of)
