(define places-of-most-tabs (iota 64 1))

(define (is-shown tab view)
  (equal? (get tab :id) (get view :selected)))

(define (id-of-marked view)
  (and (not (get view :settings)) (get view :selected)))

(define (shown-tab view)
  (find (lambda (tab) (is-shown tab view)) (get view :tabs)))

(define (place-if-in place tabs)
  (and (<= 1 place (length tabs)) place))

(define (id-at place tabs)
  (and (place-if-in place tabs)
       (get (list-ref tabs (- place 1)) :id)))

(define (place-of-shown view)
  (let place-from ((tabs (get view :tabs)) (place 1))
    (cond
     ((null? tabs) #f)
     ((is-shown (car tabs) view) place)
     (else (place-from (cdr tabs) (+ place 1))))))

(define (place-after-steps steps view)
  (let ((place (place-of-shown view)))
    (and place (place-if-in (+ place steps) (get view :tabs)))))

(define (id-after-steps-around steps view)
  (let ((place (place-of-shown view)) (tabs (get view :tabs)))
    (and place
         (id-at (+ 1 (modulo (+ place -1 steps) (length tabs))) tabs))))

(define (is-to-check tab view)
  (and (not (is-shown tab view))
       (memq (state-of tab) '(:blocked :error :done))))

(define (id-to-check view)
  (let* ((tabs (get view :tabs))
         (from-shown (or (member (shown-tab view) tabs) '()))
         (found
          (find (lambda (tab) (is-to-check tab view))
                (append from-shown tabs))))
    (and found (get found :id))))

(define (count-to-check view)
  (length
   (filter (lambda (tab) (is-to-check tab view)) (get view :tabs))))

(define (id-in-or-shown ids view)
  (if (null? ids)
      (get view :selected)
      (car ids)))

(define (is-drawer-open view)
  (let ((tab (shown-tab view)))
    (and tab (get tab :drawer))))

(define (terminal-without-keyboard view)
  (if (eq? (get view :focus) :agent)
      :drawer
      :agent))

(define (what-has-keyboard view)
  (cond
   ((not (shown-tab view)) :window)
   ((eq? (get view :focus) :drawer) :drawer)
   (else :tab)))

(define (entry-of-folder folder)
  (list (string-append (name-of-folder folder) "  " folder)
        'open-tab-in
        folder))

(define (entries-of-folders folders)
  (append (list (list :title "다른 폴더에서 새 탭"))
          (map entry-of-folder folders)
          (if (null? folders) '() (list :line))
          (list (list "폴더 고르기…" 'choose-tab-folder))))

(define (entries-of-tab id)
  (list
   (list "이름 바꾸기" 'rename-tab id)
   (list "탭 닫기" 'close-tab id)))
