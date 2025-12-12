; Day 1
; Part 1

(define result 0)

(define count
  (let ((total 50) (freq 220))
    (lambda (x)
      (define new_total (let ((prelim_result (+ total (remainder x 100))))
        (if (> prelim_result 99) (- prelim_result 100)
            (if (< prelim_result 0) (+ prelim_result 100)
                prelim_result))))
      (out 1 (list (* 10 new_total) 50))
      (set! total new_total)
      (let ((r (random 10)))
            (if (and (<= freq 880) (= 1 r)) ((lambda ()
                           (set! freq (* 2 freq))
                           (out 2 freq))) (if (and (>= freq 55) (= 2 r)) ((lambda ()
                                (set! freq (* 0.5 freq))
                                (out 2 freq))) '())))
      (set! result (if (= total 0) (+ result 1) result))
;      total)))
      '())))

(define clocker_callback
  (let (( line_num 1 ))
    (lambda (next_value)
      (out 0 line_num)
      (set! line_num (+ line_num 1)))))

(listen 2 :float (lambda (next_value) (clocker_callback next_value)))

(listen 1 'set (lambda (next_value) (if (pair? next_value) (count ((lambda (s)
    (let ((str (symbol->string (car s))))
        (let ((p (substring str 0 1))
              (num (string->number (substring str 1))))
          (if (string=? p "L") (* -1 num) num)))) next_value)) '())))

(post result)

; Part 2
