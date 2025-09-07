
(define-private (mint-boom (entry (tuple (name (string-utf8 80)) (number uint) (uri (string-ascii 2048)) (mime-type (string-ascii 129)) (hash (buff 64))))
    (context (tuple (creator principal) (creator-name (optional (tuple (namespace (buff 20)) (name (buff 48))))) (series-name (string-utf8 80)) (count uint) (ids (list 10 uint)))))
  (begin (print context)))

(define-public (mint-series (creator principal) (creator-name (optional (tuple (namespace (buff 20)) (name (buff 48))))) (series-name (string-utf8 80)) (copies (list 10 (tuple (name (string-utf8 80)) (number uint) (uri (string-ascii 2048)) (mime-type (string-ascii 129)) (hash (buff 64))))))
  (let ((context
      (fold mint-boom copies {creator: creator, creator-name: creator-name, series-name: series-name, count: u0, ids: (list)})))
    (ok {count: (get count context), ids: (get ids context)})))

(define-private (mint-boom-fail (entry (tuple (name (string-utf8 80)) (number uint) (uri (string-ascii 2048)) (mime-type (string-ascii 129)) (hash (buff 64))))
    (context (tuple (creator principal) (creator-name (optional (tuple (namespace (buff 20)) (name (buff 48))))) (series-name (string-utf8 80)) (count uint) (ids (list 10 uint)))))
  (begin (print entry) (print context)))

(define-public (mint-series-fail (creator principal) (creator-name (optional (tuple (namespace (buff 20)) (name (buff 48))))) (series-name (string-utf8 80)) (copies (list 10 (tuple (name (string-utf8 80)) (number uint) (uri (string-ascii 2048)) (mime-type (string-ascii 129)) (hash (buff 64))))))
  (let ((context
      (fold mint-boom-fail copies {creator: creator, creator-name: creator-name, series-name: series-name, count: u0, ids: (list)})))
    (ok {count: (get count context), ids: (get ids context)})))

(define-public (mint-boom-wrapper (entry (tuple (name (string-utf8 80)) (number uint) (uri (string-ascii 2048)) (mime-type (string-ascii 129)) (hash (buff 64))))
    (context (tuple (creator principal) (creator-name (optional (tuple (namespace (buff 20)) (name (buff 48))))) (series-name (string-utf8 80)) (count uint) (ids (list 10 uint)))))
  (ok (mint-boom-fail entry context)))
