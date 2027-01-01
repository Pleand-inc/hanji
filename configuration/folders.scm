(define home-folder "~/")

(define (is-home folder)
  (string=? folder home-folder))

(define (last-part separator path)
  (let ((parts (reverse (string-split path separator))))
    (or (find (lambda (part) (not (string=? part ""))) parts)
        path)))

(define (name-of-folder folder)
  (if (is-home folder)
      "홈 폴더"
      (fold last-part folder separators-of-paths)))

(define-value 'chosen-start-folder #f)
(define-value 'added-start-folder #f)

(define (with-added-folder folders)
  (let ((added (value 'added-start-folder)))
    (if (and added (not (member added folders)))
        (cons added folders)
        folders)))

(define (chosen-among folders)
  (let ((chosen (value 'chosen-start-folder)))
    (if (and chosen (member chosen folders))
        chosen
        (car folders))))

(define (folder-to-start-in used-before)
  (or (value 'chosen-start-folder)
      (find (lambda (folder) (not (is-home folder))) used-before)
      home-folder))
