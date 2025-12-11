; Day 1
; Part 1

(define result 0)

(define count
  (let ((total 50))
    (lambda (x)
      (set! total (let ((prelim_result (+ total (remainder x 100))))
        (if (> prelim_result 99) (- prelim_result 100)
            (if (< prelim_result 0) (+ prelim_result 100)
                prelim_result))))
      (set! result (if (= total 0) (+ result 1) result))
;      total)))
      '())))

(listen 1 'set (lambda (next_value) (if (pair? next_value) (count ((lambda (s)
    (let ((str (symbol->string (car s))))
        (let ((p (substring str 0 1))
              (num (string->number (substring str 1))))
          (if (string=? p "L") (* -1 num) num)))) next_value)) '())))

(post result)

; Part 2
