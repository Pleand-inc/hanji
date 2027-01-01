(define (free-option option value)
  (table :option option :value value :set-in #f :refused #f))

(define (option-set-in place)
  (lambda (option) (put option :set-in place)))

(define free-folder (free-option :new-tab-folder "~/"))
(define free-notifications (free-option :notifications #t))
(define refused-notifications (put free-notifications :refused #t))
(define free-size (free-option :font-size 14))
(define free-tabs-that-are-off (free-option :start-agents :when-shown))

(define folder-with-a-long-name
  (put free-folder
       :value
       "~/work/reconcile-the-payments-of-last-month-and-send-the-settlement-report-to-us"))

(define size-of-a-file
  ((option-set-in "init.scm") (put free-size :value 15)))

(define free-options
  (list
   free-folder
   free-tabs-that-are-off
   (free-option :start-maximised #f)
   free-notifications
   (free-option :font-families '("Menlo" "Apple SD Gothic Neo"))
   free-size
   (free-option :bright-bold #f)
   (free-option :opacity 1)
   (free-option :cursor-shape :block)
   (free-option :cursor-blink #f)
   (free-option :copy-on-select #t)
   (free-option :option-key :alt)
   (free-option :relay #f)))

(define options-with-a-font-of-a-file
  (map (lambda (option)
         (if (memq (get option :option) '(:font-families :font-size))
             ((option-set-in "init.scm") option)
             option))
       free-options))

(define options-of-the-default
  (map (option-set-in :default-configuration) free-options))

(define search-without-a-text
  (table :text "" :count #f :place #f :more #f))

(define search-with-matches
  (table :text "error" :count 3 :place 2 :more #f))

(define search-without-a-match
  (table :text "zzz" :count 0 :place #f :more #f))

(define search-with-too-many-matches
  (table :text "e" :count 10000 :place 1 :more #t))
