# One of two copies of the image, started beside the other; it stays up a minute so both are up at once.
. "$V/s/after.sh"
g 'sleep 60; cut -d. -f1 /proc/uptime'
