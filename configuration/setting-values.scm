(define least-size-of-text 6)
(define greatest-size-of-text 72)

(define (size-after-steps steps view)
  (max least-size-of-text
       (min greatest-size-of-text
            (+ (get view :font-size) steps))))

(define (value-read-as words value)
  (table :words words :value value))

(define (setting-of option name control)
  (table
   :option option
   :name name
   :control control
   :words ""
   :values '()
   :width :size-choice))

(define on-and-off
  (list
   (value-read-as "켬" #t)
   (value-read-as "끔" #f)))

(define (switch-of option name)
  (put (setting-of option name :switch) :values on-and-off))

(define (choices-of option name values)
  (put (setting-of option name :choices) :values values))

(define (opener-of option name command)
  (put (setting-of option name :opener) :command command))

(define setting-of-folder
  (put (opener-of :new-tab-folder "시작 폴더" 'choose-new-tab-folder)
       :words
       "새 탭이 여기에서 열려요"))

(define setting-of-the-tabs-that-are-off
  (put (put (choices-of :start-agents
                        "꺼진 탭"
                        (list
                         (value-read-as "볼 때 시작" :when-shown)
                         (value-read-as "바로 시작" :at-once)))
            :words
            "hanji를 다시 켰을 때")
       :width
       :size-wide-choice))

(define setting-of-notifications
  (switch-of :notifications "알림"))

(define setting-of-size
  (setting-of :font-size "글자 크기" :steps))

(define settings-of-the-start
  (list
   setting-of-folder
   setting-of-the-tabs-that-are-off
   (switch-of :start-maximised "최대화해서 열기")
   setting-of-notifications))

(define settings-of-the-look
  (list
   (opener-of :font-families "글꼴" 'choose-font-family)
   setting-of-size
   (choices-of :opacity
               "배경의 진하기"
               (list
                (value-read-as "100%" 1)
                (value-read-as "90%" 0.9)
                (value-read-as "80%" 0.8)))
   (choices-of :cursor-shape
               "커서 모양"
               (list
                (value-read-as "네모" :block)
                (value-read-as "막대" :bar)
                (value-read-as "밑줄" :underline)))
   (switch-of :cursor-blink "커서 깜빡임")
   (switch-of :bright-bold "굵은 글자 밝게")))

(define setting-of-copying
  (switch-of :copy-on-select "선택하면 복사"))

(define setting-of-the-option-key
  (choices-of :option-key
              "Option 키"
              (list
               (value-read-as "Alt" :alt)
               (value-read-as "글자" :characters))))

(define settings-of-the-input
  (if has-an-option-key
      (list setting-of-copying setting-of-the-option-key)
      (list setting-of-copying)))

(define settings-in-groups
  (list
   (table :title "시작" :settings settings-of-the-start :has-sample #f)
   (table :title "모양" :settings settings-of-the-look :has-sample #t)
   (table :title "입력" :settings settings-of-the-input :has-sample #f)))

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

(define (is-none-of-the-choices setting option)
  (and (eq? (get setting :control) :choices)
       (not (offered-in-force setting option))))

(define (second-line setting option)
  (let ((words (words-in-force setting option)) (set-in (get option :set-in)))
    (cond
     ((is-kept-from-telling option) words-of-refused-notifications)
     ((eq? set-in :default-configuration)
      (string-append "기본 설정을 쓰고 있어요: " words))
     (set-in (string-append set-in "에서 정한 값이에요: " words))
     ((is-none-of-the-choices setting option) words)
     (else (get setting :words)))))
