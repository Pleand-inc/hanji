(define least-size-of-text 6)
(define greatest-size-of-text 72)

(define (size-after-steps steps view)
  (max least-size-of-text
       (min greatest-size-of-text
            (+ (get view :font-size) steps))))

(define (value-read-as words value)
  (table :words words :value value))

(define (words-that-run command words)
  (table :words words :command command))

(define (setting-of option name)
  (table :option option :name name :values '() :buttons '()))

(define on-and-off
  (list
   (value-read-as "켬" #t)
   (value-read-as "끔" #f)))

(define setting-of-folder
  (put (setting-of :new-tab-folder "새 탭의 폴더")
       :buttons
       (list (words-that-run 'choose-new-tab-folder "고르기"))))

(define setting-of-notifications
  (put (setting-of :notifications "알림") :values on-and-off))

(define setting-of-size
  (put (setting-of :font-size "글자 크기")
       :buttons
       (list
        (words-that-run 'make-font-smaller "작게")
        (words-that-run 'make-font-larger "크게"))))

(define settings-of-new-tabs-and-the-start
  (list
   setting-of-folder
   (put (setting-of :start-agents "에이전트 시작")
        :values
        (list
         (value-read-as "볼 때" :when-shown)
         (value-read-as "바로" :at-once)))
   setting-of-notifications
   (put (setting-of :start-maximised "시작할 때 최대화") :values on-and-off)))

(define settings-of-the-terminals
  (list
   (put (setting-of :font-families "글꼴")
        :buttons
        (list (words-that-run 'choose-font-family "고르기")))
   setting-of-size
   (put (setting-of :opacity "배경의 진하기")
        :values
        (list
         (value-read-as "100%" 1)
         (value-read-as "90%" 0.9)
         (value-read-as "80%" 0.8)))
   (put (setting-of :cursor-shape "커서 모양")
        :values
        (list
         (value-read-as "네모" :block)
         (value-read-as "막대" :bar)
         (value-read-as "밑줄" :underline)))
   (put (setting-of :cursor-blink "커서 깜빡임") :values on-and-off)
   (put (setting-of :bright-bold "굵은 글자 밝게") :values on-and-off)))

(define setting-of-copying
  (put (setting-of :copy-on-select "선택하면 복사") :values on-and-off))

(define setting-of-the-option-key
  (put (setting-of :option-key "Option 키")
       :values
       (list
        (value-read-as "Alt" :alt)
        (value-read-as "글자" :characters))))

(define settings-of-the-keys-and-the-mouse
  (if has-an-option-key
      (list setting-of-copying setting-of-the-option-key)
      (list setting-of-copying)))

(define settings-in-groups
  (list
   settings-of-new-tabs-and-the-start
   settings-of-the-terminals
   settings-of-the-keys-and-the-mouse))

(define (option-of setting options)
  (find (lambda (option)
          (eq? (get option :option) (get setting :option)))
        options))

(define (is-in-force offered option)
  (equal? (get offered :value) (get option :value)))

(define (offered-in-force setting option)
  (find (lambda (offered) (is-in-force offered option))
        (get setting :values)))

(define (digits-before-the-point number)
  (car (string-split (number->string number) ".")))

(define (in-percent part)
  (string-append (digits-before-the-point (round (* 100 part))) "%"))

(define (words-without-an-offer option)
  (let ((value (get option :value)))
    (case (get option :option)
      ((:font-families) (if (null? value) font-without-a-setting (car value)))
      ((:font-size) (number->string value))
      ((:opacity) (in-percent value))
      (else value))))

(define (words-in-force setting option)
  (let ((offered (offered-in-force setting option)))
    (if offered
        (get offered :words)
        (words-without-an-offer option))))

(define (is-kept-from-telling option)
  (and (get option :refused) (get option :value)))

(define (second-line setting option)
  (let ((words (words-in-force setting option)) (set-in (get option :set-in)))
    (cond
     ((is-kept-from-telling option) words-of-refused-notifications)
     ((eq? set-in :default-configuration)
      (string-append "기본 설정을 쓰고 있어요: " words))
     (set-in (string-append set-in "에서 정한 값이에요: " words))
     ((offered-in-force setting option) "")
     (else words))))
