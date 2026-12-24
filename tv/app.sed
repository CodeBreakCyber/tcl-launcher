/^auto_start_2_para = --silent$/d
s/^auto_start_1_delay = 10$/auto_start_1_delay = 0/
s/^auto_start_2 = MstarLauncher$/auto_start_2 = GO_UI_UPDATE/
s/^auto_start_2_delay = 3$/auto_start_2_delay = 2/
61s/^\/\///
61s/GO_UI/MstarLauncher/
62s/^\/\///
63s/^\/\///
63s/3$/10/
102s/=y/=n/
132s/$/\nhotkey1=MENU/
