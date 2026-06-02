IMAGE := aish

.PHONY: build extract clean

build:
	nerdctl build -t $(IMAGE) -f Containerfile .

extract:
	nerdctl create --name aish-tmp $(IMAGE)
	nerdctl cp aish-tmp:/aish ./aish
	nerdctl rm aish-tmp

clean:
	-nerdctl rmi $(IMAGE)
