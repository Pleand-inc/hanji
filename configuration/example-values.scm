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

(define (command-with-title name title)
  (table :name name :title title :chosen #f))

(define (as-chosen command)
  (put command :chosen #t))

(define command-for-a-new-tab (command-with-title 'new-tab "새 탭"))

(define command-with-a-long-title
  (put command-for-a-new-tab
       :title
       "지난달의 결제 내역을 다시 맞추고 환불 요청을 하나씩 확인한 뒤 정산 보고서를 만들어 재무팀에게 보내는 에이전트를 새 탭에서 시작하기"))

(define several-commands
  (list
   (as-chosen command-for-a-new-tab)
   (command-with-title 'open-folders "다른 폴더에서 새 탭…")
   (command-with-title 'select-tab-before "이전 탭")
   (command-with-title 'select-tab-after "다음 탭")
   (command-with-title 'select-tab-to-check "확인할 다음 탭")
   (command-with-title 'move-tab-up "탭을 위로")
   (command-with-title 'move-tab-down "탭을 아래로")
   (command-with-title 'rename-tab "탭 이름 바꾸기")
   (command-with-title 'toggle-drawer "서랍 열고 닫기")
   (command-with-title 'move-keyboard "에이전트와 서랍 오가기")))

(define (palette-with-commands typed commands)
  (table :text typed :commands commands :expression #f :answer #f))

(define palette-with-every-command (palette-with-commands "" several-commands))

(define palette-with-found-commands
  (palette-with-commands
   "서랍"
   (list
    (as-chosen (command-with-title 'toggle-drawer "서랍 열고 닫기"))
    (command-with-title 'move-keyboard "에이전트와 서랍 오가기")
    (command-with-title 'close-tab "탭이나 서랍 닫기"))))

(define palette-without-a-command (palette-with-commands "zzz" '()))

(define (palette-with-answer typed answer)
  (table :text typed :commands '() :expression #t :answer answer))

(define palette-with-an-expression (palette-with-answer "(iota 40)" #f))

(define palette-with-a-value
  (palette-with-answer
   "(iota 40)"
   (table
    :sentence #f
    :lines
    (list
     "(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21"
     "22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39)"))))

(define palette-with-an-error
  (palette-with-answer
   "(length 3)"
   (table
    :sentence "1번째 글자: 값의 종류가 맞지 않아요"
    :lines
    (list
     "the first argument has another kind than expected"
     "expected a list"
     "found the integer 3"))))

(define search-without-a-text
  (table :text "" :count #f :place #f :more #f))

(define search-with-matches
  (table :text "error" :count 3 :place 2 :more #f))

(define search-without-a-match
  (table :text "zzz" :count 0 :place #f :more #f))

(define search-with-too-many-matches
  (table :text "e" :count 10000 :place 1 :more #t))
