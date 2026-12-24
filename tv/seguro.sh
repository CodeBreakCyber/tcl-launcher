# launcher nuevo: si 3 encendidos seguidos no llegan a 40 s sanos, vuelve la configuracion de fabrica
echo x >>/Customer/arranque.n
if [ `cat /Customer/arranque.n | wc -l` -gt 3 ]; then cp /OAD/indice/original/app.cfg /Customer/app.cfg; rm -f /Customer/arranque.n; sync; fi
