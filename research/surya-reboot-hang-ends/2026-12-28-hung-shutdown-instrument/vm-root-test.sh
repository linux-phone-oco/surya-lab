exec > /dev/console 2>&1
verb=$(grep -o 'VERB=[a-z]*' /proc/cmdline | cut -d= -f2)
# stands in for the petter of the memory image: holds the watchdog, pets, has no magic close; systemd-shutdown kills it
setsid sh -c 'exec 3>/dev/watchdog0; while :; do echo -n . >&3; sleep 2; done' &
PATH=/vm:$PATH setsid nc -l -p 9002 < /dev/kmsg > /dev/null 2>&1 &
sleep 3
sh /vm/arm-$verb.sh; echo "vm: arm ended $?"
sleep 2
sh /vm/send-$verb.sh; echo "vm: send ended $?"
